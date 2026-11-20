//! Fast travel as the client shows it (src/systems/travel/travel.js): the route's pixels, the time and the fare, the
//! arrival hour; the speed dials of an accelerated journey (src/systems/travel/travelPace.js); and the journey's ask the
//! client sends (src/scenes/journeyFares.js `journeyArgs`, checked as src/net/realm/actKinds.js checks it).
//!
//! The home decides the journey: it reruns the time and the fare, takes the gold and answers the minutes. The client
//! computes them to show the travel window's numbers before it asks.

use crate::js::JsMath;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js;
use crate::world::world_pixel_ok;

/// The climates of the map's pixels (MapsFile's climate indices).
pub mod climate {
    pub const OCEAN: i64 = 223;
    pub const DESERT: i64 = 224;
    pub const DESERT2: i64 = 225;
    pub const MOUNTAIN: i64 = 226;
    pub const RAINFOREST: i64 = 227;
    pub const SWAMP: i64 = 228;
    pub const SUBTROPICAL: i64 = 229;
    pub const MOUNTAIN_WOODS: i64 = 230;
    pub const WOODLANDS: i64 = 231;
    pub const HAUNTED_WOODLANDS: i64 = 232;
}

/// Each climate's row in the terrain modifiers, from the ocean on.
pub const CLIMATE_INDICES: [i64; 10] = [0, 0, 0, 1, 2, 3, 4, 5, 5, 5];
pub const TERRAIN_MOVEMENT_MODIFIERS: [i64; 6] = [240, 220, 200, 200, 230, 250];
/// A dragon's transport modifier: it flies.
pub const DRAGON_TRANSPORT_MODIFIER: i64 = 64;

/// A map pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pixel {
    pub x: i64,
    pub y: i64,
}

/// The pixels a journey crosses, start excluded, end included: classic's line walk.
pub fn walk_travel_path(start: Pixel, end: Pixel) -> Vec<Pixel> {
    let (mut px, mut py) = (start.x, start.y);
    let (dx, dy) = (end.x - px, end.y - py);
    let (adx, ady) = (dx.abs(), dy.abs());
    let furthest = if adx <= ady { ady } else { adx };
    let sx = if dx >= 0 { 1 } else { -1 };
    let sy = if dy >= 0 { 1 } else { -1 };
    let mut path = Vec::with_capacity(furthest.max(0) as usize);
    let mut inc = 0;
    for _ in 0..furthest {
        if furthest == adx {
            px += sx;
            inc += ady;
            if inc > adx {
                inc -= adx;
                py += sy;
            }
        } else {
            py += sy;
            inc += adx;
            if inc > ady {
                inc -= ady;
                px += sx;
            }
        }
        path.push(Pixel { x: px, y: py });
    }
    path
}

/// The minutes one pixel of a journey costs. A climate outside the table costs nothing, as in the JS.
pub fn travel_pixel_minutes(
    terrain: i64,
    transport_modifier: i64,
    travel_ship: bool,
    sleep_mode_inn: bool,
    flying: bool,
) -> i64 {
    let mut m = if flying {
        (102 * transport_modifier) >> 8
    } else if terrain == climate::OCEAN {
        if travel_ship {
            51
        } else {
            255
        }
    } else {
        let modifier = usize::try_from(terrain - climate::OCEAN)
            .ok()
            .and_then(|i| CLIMATE_INDICES.get(i))
            .map(|&i| TERRAIN_MOVEMENT_MODIFIERS[i as usize]);
        match modifier {
            Some(t) => (((102 * transport_modifier) >> 8) * (256 - t + 256)) >> 8,
            None => 0,
        }
    };
    if !sleep_mode_inn {
        m = (300 * m) >> 8;
    }
    m
}

/// How a journey goes, as the travel window sets it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TripOptions {
    /// Cautiously (twice the time).
    pub speed_cautious: bool,
    /// Sleeping at inns (paid nights).
    pub sleep_mode_inn: bool,
    /// By ship over the sea.
    pub travel_ship: bool,
    pub has_horse: bool,
    pub has_cart: bool,
    pub has_dragon: bool,
}

/// A journey's time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TravelTime {
    pub minutes: i64,
    pub ocean_pixels: i64,
}

/// A journey's minutes over the climates `climate_at` reads, and how many of its pixels are sea. `sea_mult` is the
/// season's sea (a storm season's tide; 1 otherwise), which a dragon flies over.
pub fn calculate_travel_time(
    start: Pixel,
    end: Pixel,
    o: &TripOptions,
    sea_mult: f64,
    climate_at: impl Fn(i64, i64) -> i64,
) -> TravelTime {
    let transport = if o.has_dragon {
        DRAGON_TRANSPORT_MODIFIER
    } else if o.has_horse {
        128
    } else if o.has_cart {
        192
    } else {
        256
    };
    let mut minutes = 0.0;
    let mut ocean_pixels = 0;
    for p in walk_travel_path(start, end) {
        let terrain = climate_at(p.x, p.y);
        if terrain == climate::OCEAN {
            ocean_pixels += 1;
        }
        let m =
            travel_pixel_minutes(terrain, transport, o.travel_ship && !o.has_dragon, o.sleep_mode_inn, o.has_dragon);
        minutes += if terrain == climate::OCEAN && sea_mult != 1.0 && !o.has_dragon {
            (m as f64 * sea_mult).floor()
        } else {
            m as f64
        };
    }
    let minutes = if o.speed_cautious { minutes } else { f64::from(js::to_int32(minutes) >> 1) };
    TravelTime { minutes: minutes as i64, ocean_pixels }
}

/// What a journey's fare is paid with: the inns' pieces, and the whole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TripCost {
    pub pieces_cost: f64,
    pub total_cost: f64,
}

/// What lightens a fare.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FareOptions {
    pub sleep_mode_inn: bool,
    /// The traveller owns a ship (or a knight's order carries them).
    pub has_ship: bool,
    pub travel_ship: bool,
    /// A knight in his order's region sleeps free.
    pub free_tavern_rooms: bool,
    pub has_dragon: bool,
}

/// A journey's fare before the server's scaling.
pub fn calculate_trip_cost(travel_time_minutes: f64, ocean_pixels: f64, o: &FareOptions) -> TripCost {
    let hours = ((travel_time_minutes + 59.0) / 60.0).trunc();
    let mut pieces = 0.0;
    if o.sleep_mode_inn && !o.free_tavern_rooms {
        pieces = (5.0 * ((hours - ocean_pixels) / 24.0).trunc()).js_max(0.0);
        pieces += 5.0;
    }
    let mut total = pieces;
    if ocean_pixels > 0.0 && !o.has_ship && o.travel_ship && !o.has_dragon {
        total += 25.0 * ((ocean_pixels / 24.0).trunc() + 1.0);
    }
    TripCost { pieces_cost: pieces, total_cost: total }
}

/// The minutes added so a journey arrives in daylight: a cautious traveller arrives after 07:10 and by 17:59; one who
/// shuns the sun waits for dusk.
pub fn arrival_clamp_minutes(classic_minutes: f64, speed_cautious: bool, sun_averse: bool) -> f64 {
    let hour = (classic_minutes / 60.0).trunc() % 24.0;
    let minute = classic_minutes % 60.0;
    if sun_averse {
        return if (6.0..18.0).contains(&hour) { (18.0 - hour) * 60.0 } else { 0.0 };
    }
    if !speed_cautious {
        0.0
    } else if hour < 7.0 || (hour == 7.0 && minute < 10.0) {
        (7.0 - hour) * 60.0 + (10.0 - minute)
    } else if hour > 17.0 {
        (31.0 - hour) * 60.0 + (10.0 - minute)
    } else {
        0.0
    }
}

/// The days a journey takes, any part of one counted whole.
pub fn travel_days(minutes: f64) -> f64 {
    ((minutes + 1439.0) / 1440.0).trunc()
}

// ---- the speed dials ----

/// The steps a dial walks.
pub const PACE_STEPS: [f64; 7] = [5.0, 10.0, 20.0, 30.0, 40.0, 60.0, 100.0];
/// The top on a road or a track, and anywhere else.
pub const ROAD_PACE_MAX: f64 = 100.0;
pub const OPEN_PACE_MAX: f64 = 60.0;
/// The tops a wild zone holds the dials under, when its cap names none.
pub const WILD_PACE_CAP_ROAD: f64 = 40.0;
pub const WILD_PACE_CAP_OPEN: f64 = 20.0;
/// The key the dials are kept under in the app's storage.
pub const TRAVEL_PACE_STORE_KEY: &str = "dfjs.travel.pace2";

/// The step at or under `n` and the ground's top; the lowest for a number that is not one.
pub fn clamp_pace(n: f64, on_road: bool) -> f64 {
    let top = if on_road { ROAD_PACE_MAX } else { OPEN_PACE_MAX };
    if !n.is_finite() {
        return PACE_STEPS[0];
    }
    PACE_STEPS.iter().copied().rfind(|&s| s <= n && s <= top).unwrap_or(PACE_STEPS[0])
}

/// The two dials: the journey's speed, and the slowest it runs while enemies are near.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaceDial {
    Speed,
    Foe,
}
impl PaceDial {
    /// A dial by its stored name.
    pub fn of(name: &str) -> Option<PaceDial> {
        match name {
            "speed" => Some(PaceDial::Speed),
            "foe" => Some(PaceDial::Foe),
            _ => None,
        }
    }
}

/// The player's dials, the ground under the journey and a wild zone's cap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TravelPace {
    pub speed: f64,
    pub foe: f64,
    /// On a road or a track.
    pub on_road: bool,
    /// A wild zone's tops (road, open).
    pub zone_cap: Option<(f64, f64)>,
}
impl Default for TravelPace {
    fn default() -> Self {
        TravelPace { speed: OPEN_PACE_MAX, foe: 5.0, on_road: false, zone_cap: None }
    }
}
impl TravelPace {
    /// The dials as kept in storage (`{"speed":60,"foe":5}`): a boot stands on no known road, so each is clamped to
    /// the open top. A bad word keeps the defaults.
    pub fn from_stored(raw: Option<&str>) -> Self {
        let mut p = TravelPace::default();
        if let Some(v) = raw.and_then(|r| serde_json::from_str::<Value>(r).ok()) {
            if let Some(n) = v.get("speed").and_then(Value::as_f64) {
                p.speed = clamp_pace(n, false);
            }
            if let Some(n) = v.get("foe").and_then(Value::as_f64) {
                p.foe = clamp_pace(n, false);
            }
        }
        p
    }
    /// The dials as storage keeps them.
    pub fn stored(&self) -> String {
        format!("{{\"speed\":{},\"foe\":{}}}", js::num_str(self.speed), js::num_str(self.foe))
    }
    fn top_on(&self, on_road: bool) -> f64 {
        let t = if on_road { ROAD_PACE_MAX } else { OPEN_PACE_MAX };
        match self.zone_cap {
            Some((road, open)) => t.js_min(if on_road { road } else { open }),
            None => t,
        }
    }
    fn dial(&self, d: PaceDial) -> f64 {
        match d {
            PaceDial::Speed => self.speed,
            PaceDial::Foe => self.foe,
        }
    }
    /// The ground under the journey changed.
    pub fn set_ground(&mut self, on_road: bool) {
        self.on_road = on_road;
    }
    /// A wild zone's cap, or none. A top it names as 0 or not at all is the wild default.
    pub fn set_zone_cap(&mut self, cap: Option<(f64, f64)>) {
        let or = |v: f64, d: f64| if v == 0.0 || v.is_nan() { d } else { v };
        self.zone_cap = cap.map(|(road, open)| (or(road, WILD_PACE_CAP_ROAD), or(open, WILD_PACE_CAP_OPEN)));
    }
    /// A dial as it runs now, under the ground's and the zone's top.
    pub fn now(&self, d: PaceDial) -> f64 {
        self.dial(d).js_min(self.top_on(self.on_road))
    }
    /// The rate a journey on this ground runs at.
    pub fn rate_on(&self, on_road: bool) -> f64 {
        self.top_on(on_road).js_min(self.speed)
    }
    /// Sets a dial (clamped to a step under the ground's top); answers what it holds.
    pub fn set(&mut self, d: PaceDial, n: f64) -> f64 {
        let v = clamp_pace(n, self.on_road);
        match d {
            PaceDial::Speed => self.speed = v,
            PaceDial::Foe => self.foe = v,
        }
        v
    }
    /// One step up (`dir` > 0) or down.
    pub fn step(&mut self, d: PaceDial, dir: f64) -> f64 {
        let cur = clamp_pace(self.now(d), true);
        let i = PACE_STEPS.iter().position(|&s| s == cur).map_or(-1, |i| i as i64);
        let i = (i + if dir > 0.0 { 1 } else { -1 }).clamp(0, PACE_STEPS.len() as i64 - 1);
        self.set(d, PACE_STEPS[i as usize])
    }
    /// Can the dial go higher here?
    pub fn can_rise(&self, d: PaceDial) -> bool {
        self.now(d) < self.top_on(self.on_road)
    }
}

// ---- the journey's ask ----

/// How a journey goes (`w`): Daggerfall's fast travel, Immersive Travel's driver or captain, or a seat in another's
/// wagon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JourneyWay {
    Fast = 0,
    Carriage = 1,
    Seafarer = 2,
    Rider = 3,
}
/// The most minutes a journey's answer may put on the held clock.
pub const JOURNEY_MINUTES_MOST: i64 = 2 * 8192 * 512;

/// The Immersive Travel window a journey was picked in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Immersive {
    Carriage,
    Seafarer,
}

/// The `journey` act the client sends: where to, from where, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JourneyAsk {
    pub to: Pixel,
    pub origin: Pixel,
    pub speed_cautious: bool,
    pub sleep_mode_inn: bool,
    pub travel_ship: bool,
    pub way: JourneyWay,
    /// The journey leads riders in the traveller's wagon.
    pub leads_riders: bool,
}

/// What the travel window's pick says about the journey.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JourneyPick {
    pub to: Pixel,
    /// The pick is a seat beside another's wagon.
    pub beside: bool,
    pub speed_cautious: bool,
    pub sleep_mode_inn: bool,
    pub travel_ship: bool,
    pub immersive: Option<Immersive>,
}

/// The journey's way: a rider when the traveller sits beside another's wagon, else the window's.
pub fn journey_way_of(pick: &JourneyPick, seated: bool) -> JourneyWay {
    if pick.beside && seated {
        JourneyWay::Rider
    } else {
        match pick.immersive {
            Some(Immersive::Seafarer) => JourneyWay::Seafarer,
            Some(Immersive::Carriage) => JourneyWay::Carriage,
            None => JourneyWay::Fast,
        }
    }
}

/// The journey ask for a pick from `origin`, the traveller `seated` in another's wagon or carrying `passengers`.
pub fn journey_args(pick: &JourneyPick, origin: Pixel, seated: bool, passengers: usize) -> JourneyAsk {
    let way = journey_way_of(pick, seated);
    JourneyAsk {
        to: pick.to,
        origin,
        speed_cautious: pick.speed_cautious,
        sleep_mode_inn: pick.sleep_mode_inn,
        travel_ship: pick.travel_ship,
        way,
        leads_riders: way != JourneyWay::Rider && !pick.beside && passengers > 0,
    }
}

impl JourneyAsk {
    /// The act's arguments on the wire.
    pub fn to_json(&self) -> Value {
        let mut o = serde_json::json!({
            "to": [self.to.x, self.to.y],
            "o": [self.origin.x, self.origin.y],
            "sp": u8::from(self.speed_cautious),
            "inn": u8::from(self.sleep_mode_inn),
            "ship": u8::from(self.travel_ship),
            "w": self.way as u8,
        });
        if self.leads_riders {
            o["rd"] = Value::from(1);
        }
        o
    }
}

/// Does a journey ask, with the act id `i` the acts layer adds, pass the home's shape check (src/net/realm/actKinds.js `journey`)?
pub fn journey_ask_ok(a: &Value) -> bool {
    let id = a
        .get("i")
        .and_then(Value::as_str)
        .is_some_and(|i| i.len() == 16 && i.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    let pair = |v: Option<&Value>| {
        v.and_then(Value::as_array)
            .is_some_and(|p| p.len() == 2 && p.iter().all(|n| n.as_f64().is_some_and(world_pixel_ok)))
    };
    let flag = |v: Option<&Value>| v.is_none_or(|n| n.as_f64().is_some_and(|x| x == 0.0 || x == 1.0));
    let way = a.get("w").and_then(Value::as_f64).is_some_and(|w| js::is_safe_integer(w) && (0.0..=3.0).contains(&w));
    id && pair(a.get("to"))
        && pair(a.get("o"))
        && flag(a.get("sp"))
        && flag(a.get("inn"))
        && flag(a.get("ship"))
        && way
        && flag(a.get("rd"))
        && flag(a.get("rp"))
}

/// The line said once the home took the fare.
pub fn journey_paid_text(gold: f64) -> String {
    if gold > 0.0 {
        format!("You paid {} gold for the journey.", js::grouped(gold))
    } else {
        "The journey cost you nothing.".into()
    }
}
/// The line said when a journey did not arrive and its fare came back.
pub const JOURNEY_BACK_TEXT: &str = "The journey did not arrive, so its fare was given back.";
