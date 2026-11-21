//! The Timers window's source (`src/scenes/world.js` timersSource): what the hourglass and the event board read, in
//! the JS's shape. dfo-events `board::timers::event_timer_rows` makes the rows of it.
//!
//! None offline, and none before the relay's clock has been heard (until the welcome every row would count on this
//! machine's clock). The seat list is asked of the service only by the window's own read (`ask`), at most once a
//! minute, and only while the seats are not closed to the account. The seat rows are the account's only where the
//! seats are open to it. The gate's lanes past the Bay are listed where a lane found its site.
//!
//! Each part's own law is another crate's and arrives as its rows: the Super dungeon's (`sdHost.timers()`), the fallen
//! stars' (`starfall.timerRows()`), the Elite Breach's (`egClient.timers()`), the raids' (`raidTimerList`, handed
//! `relay_of`). The kills' `fellAt` are dfo-events `board::timers::TimerHost`'s; the serpent's is gated on the omen's
//! own day by [`serpent_fell_at`].

use serde_json::{json, Map, Value};

/// How often the window's read may ask the seat service again (ms).
pub const SEAT_ASK_MS: f64 = 60_000.0;

/// `_timersSeatAsk`: when the seat list was last asked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeatAsk {
    pub last: f64,
}

impl Default for SeatAsk {
    fn default() -> Self {
        Self { last: f64::NEG_INFINITY }
    }
}

impl SeatAsk {
    /// Whether this read asks the seat list (`seatBook.read()`), noting it when it does. `open` is `seatBook?.open`
    /// (None where there is no book or no such field). With no book the ask is still noted and nothing is read.
    pub fn due(&mut self, ask: bool, open: Option<&Value>, now: f64) -> bool {
        if ask && open != Some(&Value::Bool(false)) && now - self.last > SEAT_ASK_MS {
            self.last = now;
            return true;
        }
        false
    }
}

/// `relayOf(minute)`: a classic minute as the relay's ms (`sharedWallMs(minute) + _sharedOffsetMs`), NaN for a minute
/// that is not finite. `offset` is the relay's clock less this machine's.
pub fn relay_of(minute: f64, offset: f64) -> f64 {
    if !minute.is_finite() {
        return f64::NAN;
    }
    (dfo_events::gate::clock::wall_ms_for_classic_minutes(minute) - offset) + offset
}

/// The serpent's `fellAt(day)`: its kill at this machine's site, asked only for the day the omen's site is of.
pub fn serpent_fell_at(site_day: Option<f64>, day: f64, link: impl FnOnce() -> Option<f64>) -> Option<f64> {
    match site_day {
        Some(d) if d == day => link(),
        _ => None,
    }
}

/// What the host holds, read at the window's ask.
#[derive(Debug, Clone, Default)]
pub struct TimersIn {
    /// `online` stands.
    pub online: bool,
    /// The relay's clock has been heard.
    pub clock_heard: bool,
    /// `battleNowMs()`: the relay's now.
    pub now: f64,
    /// `playerTravelPixel()`.
    pub pixel: Value,
    /// The gate omen's day site (`gateOmen.current().site`).
    pub gate_site: Option<Value>,
    /// Every lane's (`gateOmen.currents()`): its lane and its site.
    pub gate_lanes: Vec<(Value, Option<Value>)>,
    /// `gateOmen.lanesOk()`.
    pub fronts: bool,
    /// The serpent omen's site.
    pub serpent_site: Option<Value>,
    pub sd: Option<Value>,
    pub stars: Option<Value>,
    pub elite: Option<Value>,
    /// `egClient` stands (its boards' door is handed).
    pub eg_client: bool,
    /// `seatBook?.open`.
    pub seat_open: Option<Value>,
    /// `seatBook.data?.seats`.
    pub seats: Option<Value>,
    /// `seatBook.zero`.
    pub zero: Option<Value>,
    /// `REGION_NAMES[raidRegionNow()]`.
    pub region: Option<String>,
    /// `raidingPartiesOn()`.
    pub raids_on: bool,
}

/// `JS truthy` for a JSON value.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `timersSource({ ask })`: the source, or None. `raids(relay_of)` makes the raids' rows (`raidTimerList`), asked only
/// while the raids are on; `seat_ask` is the host's [`SeatAsk`] and `ask_seats` asks the seat list.
pub fn timers_source(
    t: &TimersIn,
    ask: bool,
    seat_ask: &mut SeatAsk,
    ask_seats: impl FnOnce(),
    raids: impl FnOnce(&dyn Fn(f64) -> f64) -> Value,
    offset: f64,
) -> Option<Value> {
    if !t.online || !t.clock_heard {
        return None;
    }
    let now = t.now;
    if seat_ask.due(ask, t.seat_open.as_ref(), now) {
        ask_seats();
    }
    let site_field =
        |site: &Option<Value>, key: &str| site.as_ref().and_then(|s| s.get(key)).cloned().unwrap_or(Value::Null);
    let gates: Vec<Value> = t
        .gate_lanes
        .iter()
        .filter_map(|(lane, site)| {
            let site = site.as_ref().filter(|s| truthy(s))?;
            truthy(lane).then(
                || json!({ "lane": lane, "place": site.get("place").cloned().unwrap_or(Value::Null), "site": site }),
            )
        })
        .collect();
    let open = t.seat_open == Some(Value::Bool(true));
    let mut o = Map::new();
    o.insert("now".into(), json!(now));
    o.insert("pixel".into(), t.pixel.clone());
    o.insert("gate".into(), json!({ "place": site_field(&t.gate_site, "place"), "site": t.gate_site.clone() }));
    o.insert("gates".into(), Value::Array(gates));
    o.insert("fronts".into(), Value::Bool(t.fronts));
    o.insert("serpent".into(), json!({ "place": site_field(&t.serpent_site, "near"), "site": t.serpent_site.clone() }));
    o.insert("sd".into(), t.sd.clone().unwrap_or(Value::Null));
    o.insert("stars".into(), t.stars.clone().unwrap_or(Value::Null));
    o.insert("elite".into(), t.elite.clone().unwrap_or(Value::Null));
    // the boards' door itself is the TimerHost's (board_door)
    o.insert("doors".into(), if t.eg_client { json!({}) } else { Value::Null });
    o.insert("seatsOpen".into(), Value::Bool(open));
    o.insert("seats".into(), if open { t.seats.clone().unwrap_or(Value::Null) } else { Value::Null });
    o.insert("zero".into(), if open { t.zero.clone().unwrap_or(Value::Null) } else { Value::Null });
    o.insert("region".into(), t.region.clone().map_or(Value::Null, Value::String));
    o.insert("raids".into(), if t.raids_on { raids(&|m| relay_of(m, offset)) } else { Value::Null });
    Some(Value::Object(o))
}
