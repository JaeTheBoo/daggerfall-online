//! The schedule as rows (`src/systems/eventTimers.js`): every shared moment of the online world, each row live (counting
//! to its end) or coming (counting to its start), for the Timers window and the event board. It asks each event's own
//! law; the host hands the relay's now and what it holds, in the JS's shape.

use serde::Serialize;
use serde_json::Value;

use super::seat_clock as seat;
use crate::elite::law::{eg_times, BreachRec};
use crate::gate::clock::wall_ms_for_classic_minutes;
use crate::gate::clock::{front_day_of_minute, front_lanes, shared_classic_minutes, FRONT_DAY_MINUTES};
use crate::gate::law::{game_day_at, gate_at, gate_phase, gate_times, GateTimes};
use crate::gate::law::{GATE_DAY_MINUTES, GATE_EVERY_DAYS};
use crate::js::{is_integer, is_safe_integer, num_str, round};
use crate::ketch::law::ketch_voyage_at;
use crate::ketch::words::ketch_city;
use crate::serpent::law::{serpent_at, serpent_boss_of, serpent_phase, serpent_times, SERPENT_EVERY_DAYS};
use crate::super_dungeon::law::{sd_phase, sd_rise_not_before, SdRecord, SD_COLLAPSE_MS};

const DAY_MS: f64 = 86_400_000.0;

/// One row of the schedule.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TimerRow {
    pub id: String,
    pub kind: String,
    pub title: String,
    #[serde(rename = "where")]
    pub where_: Option<String>,
    pub detail: Option<String>,
    pub live: bool,
    /// The moment the countdown runs to (relay ms): a coming row's start, a live row's end.
    pub at: f64,
    /// A live row's end; none on a coming row.
    pub until: Option<f64>,
    /// `board` where the host hands the boards' door (an Elite row).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub door: Option<&'static str>,
    /// A live row of an event no one can join any more.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shut: Option<bool>,
    /// A schedule, not an event (the fronts).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sched: Option<bool>,
    /// A star row's own pixel, as the host handed it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub px: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub py: Option<f64>,
}

impl TimerRow {
    fn new(
        id: String,
        kind: &str,
        title: String,
        at: f64,
        where_: Option<String>,
        detail: Option<String>,
        live: bool,
    ) -> Self {
        Self {
            id,
            kind: kind.into(),
            title,
            where_,
            detail,
            live,
            at,
            until: live.then_some(at),
            door: None,
            shut: None,
            sched: None,
            px: None,
            py: None,
        }
    }

    /// A row the host hands in whole (a star's), as the JS keeps its fields.
    pub fn from_value(v: &Value) -> Option<Self> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(String::from);
        Some(Self {
            id: s("id")?,
            kind: s("kind")?,
            title: s("title").unwrap_or_default(),
            where_: s("where"),
            detail: s("detail"),
            live: v.get("live").and_then(Value::as_bool).unwrap_or(false),
            at: num(v.get("at")),
            until: v.get("until").and_then(Value::as_f64),
            door: None,
            shut: v.get("shut").and_then(Value::as_bool),
            sched: v.get("sched").and_then(Value::as_bool),
            px: v.get("px").and_then(Value::as_f64),
            py: v.get("py").and_then(Value::as_f64),
        })
    }
}

/// What only the host knows: its event clocks' words of a kill, the boards' door, the ketch's station here and the
/// provinces' names in the player's language.
pub trait TimerHost {
    /// `src.gate.fellAt(day)`.
    fn gate_fell_at(&self, day: f64) -> Option<f64>;
    /// `src.serpent.fellAt(day)`.
    fn serpent_fell_at(&self, day: f64) -> Option<f64>;
    /// `src.doors.board` is handed.
    fn board_door(&self) -> bool;
    /// `ketchStationsStanding() && ketchStationHere(x, y)` (`scenes/ketch/ketchStanding.js`): the lane of the station
    /// of the province the pixel stands in, while this screen stands the stations past the Bay.
    fn ketch_station_here(&self, x: f64, y: f64) -> Option<f64>;
    /// A province's name by its lane in the player's language (`getLocalizedRegionName(regionOfTheatre(lane), ..)`):
    /// with no localized list, `fallback`, or the region's canonical name where none is given.
    fn province_name(&self, lane: f64, fallback: Option<&str>) -> String;
}

/// `Number(v)` for a JSON value (none and null as the JS reads them: NaN and 0).
pub(crate) fn num(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) if s.trim().is_empty() => 0.0,
        Some(Value::String(s)) => s.trim().parse().unwrap_or(f64::NAN),
        Some(_) => f64::NAN,
    }
}

/// A finite number field, else none.
pub(crate) fn fin(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite())
}

/// `String(v)` for a string or number field ("" for anything else).
pub(crate) fn js_str(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        _ => String::new(),
    }
}

/// A non-empty string field.
pub(crate) fn text(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from)
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// `gateEventId(n)`: a gate's event id by its number.
pub fn gate_event_id(n: f64) -> Option<String> {
    (is_safe_integer(n) && n >= 0.0).then(|| format!("gate:{}", num_str(n)))
}

/// `TIMER_GROUPS`: the window's groups, in the order it draws them.
pub const TIMER_GROUPS: [(&str, &[&str]); 5] = [
    ("world", &["gate", "serpent", "super", "star", "ketch", "front"]),
    ("spire", &["elite"]),
    ("raids", &["raid"]),
    ("seats", &["seat", "battle"]),
    ("resets", &["reset"]),
];

/// `timerGroupOf(kind)`: a kind no group names stands with the resets.
pub fn timer_group_of(kind: &str) -> &'static str {
    TIMER_GROUPS.iter().find(|(_, k)| k.contains(&kind)).map_or("resets", |(id, _)| id)
}

/// One group of `timerGroups`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TimerGroup {
    pub id: &'static str,
    pub rows: Vec<TimerRow>,
    /// How many are under way (a schedule is not).
    pub live: usize,
}

/// `timerGroups(rows)`: the rows laid out by group, a group with no row left out.
pub fn timer_groups(rows: &[TimerRow]) -> Vec<TimerGroup> {
    TIMER_GROUPS
        .iter()
        .map(|(id, _)| {
            let of: Vec<TimerRow> = rows.iter().filter(|r| timer_group_of(&r.kind) == *id).cloned().collect();
            let live = of.iter().filter(|r| r.live && r.sched != Some(true)).count();
            TimerGroup { id, rows: of, live }
        })
        .filter(|g| !g.rows.is_empty())
        .collect()
}

/// `frontDayAt(now)` (`systems/frontWords.js`).
pub fn front_day_at(now: f64) -> f64 {
    front_day_of_minute(shared_classic_minutes(now))
}

/// `frontDayStartMs(day)`.
pub fn front_day_start_ms(day: f64) -> f64 {
    round(wall_ms_for_classic_minutes(day * FRONT_DAY_MINUTES))
}

/// `frontTimerRows(now)` (`systems/frontWords.js`): today's fronts, live to the day's end, and the next two days'.
pub fn front_timer_rows(now: f64, host: &dyn TimerHost) -> Vec<TimerRow> {
    if !now.is_finite() {
        return Vec::new();
    }
    let day = front_day_at(now);
    let end = front_day_start_ms(day + 1.0);
    let pair = |d: f64| {
        let lanes = front_lanes(d);
        let name = |i: usize| lanes.get(i).map(|l| host.province_name(*l as f64, None)).unwrap_or_default();
        (name(0), name(1))
    };
    let id = |d: f64| format!("front:{}", num_str(d));
    let (a, b) = pair(day);
    let mut now_row = TimerRow::new(
        id(day),
        "front",
        format!("Past the Bay: {a} and {b}"),
        end,
        None,
        Some("Only these provinces start gates, raids, stars and Abyss Dungeons until this runs out".into()),
        true,
    );
    now_row.sched = Some(true);
    let (a, b) = pair(day + 1.0);
    let mut next = TimerRow::new(id(day + 1.0), "front", format!("Next: {a} and {b}"), end, None, None, false);
    next.sched = Some(true);
    let (a, b) = pair(day + 2.0);
    let mut then = TimerRow::new(
        id(day + 2.0),
        "front",
        format!("Then: {a} and {b}"),
        front_day_start_ms(day + 2.0),
        None,
        None,
        false,
    );
    then.sched = Some(true);
    vec![now_row, next, then]
}

/// The rows as they are laid, before the sort.
struct Rows(Vec<TimerRow>);

impl Rows {
    fn coming(
        &mut self,
        id: String,
        kind: &str,
        title: String,
        at: f64,
        where_: Option<String>,
        detail: Option<String>,
    ) {
        self.0.push(TimerRow::new(id, kind, title, at, where_, detail, false));
    }
    fn live(
        &mut self,
        id: String,
        kind: &str,
        title: String,
        until: f64,
        where_: Option<String>,
        detail: Option<String>,
    ) {
        self.0.push(TimerRow::new(id, kind, title, until, where_, detail, true));
    }
    fn shut_last(&mut self) {
        if let Some(r) = self.0.last_mut() {
            r.shut = Some(true);
        }
    }
}

fn s(x: &str) -> Option<String> {
    Some(x.into())
}

/// An Abyss Dungeon record read field by field, as the JS reads it: a field it does not read never drops the record.
fn sd_rec(v: Option<&Value>) -> Option<SdRecord> {
    let r = v.filter(|r| r.is_object())?;
    let n = |k: &str| r.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    let o = |k: &str| r.get(k).and_then(Value::as_f64);
    Some(SdRecord {
        s: n("s"),
        ph: r.get("ph").and_then(Value::as_str).unwrap_or("").into(),
        r: n("r"),
        at: n("at"),
        until: n("until"),
        next: n("next"),
        found_at: o("foundAt"),
        in_at: o("inAt"),
        fell_at: o("fellAt"),
        ..SdRecord::default()
    })
}

/// A strict number field: `Number.isFinite`/`Number.isInteger` see no number in a string, null or boolean.
fn strict(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// A non-empty string at a pointer.
fn text_at(v: &Value, p: &str) -> Option<String> {
    text(v.pointer(p))
}

/// The Sky-Ketch's row: a voyage, the same instants for everyone.
fn ketch_rows(now: f64, rows: &mut Rows, theatre: f64) {
    let kv = ketch_voyage_at(now, theatre);
    let at_where = if theatre != 0.0 { format!("Over {}", ketch_city(theatre)) } else { "Over Daggerfall".into() };
    let id = format!("ketch:{}", num_str(kv.n));
    match kv.phase.unwrap_or("") {
        "away" => rows.coming(
            id,
            "ketch",
            "The Sky-Ketch is sighted".into(),
            kv.sight_at,
            Some(at_where),
            s("It stays east of the city for seven hours"),
        ),
        "sighted" => rows.coming(
            id,
            "ketch",
            "The Sky-Ketch arrives".into(),
            kv.at,
            Some(at_where),
            s("Its anchor-lift comes down when this runs out"),
        ),
        "docked" => rows.live(
            id,
            "ketch",
            "The Sky-Ketch keeps station".into(),
            kv.depart_at,
            Some(at_where),
            s("Its anchor-lift is down in the fields east of the city until this runs out"),
        ),
        _ => rows.live(
            id,
            "ketch",
            "The Sky-Ketch weighs anchor".into(),
            kv.end_at,
            Some(at_where),
            s("The crews aboard have until this runs out"),
        ),
    }
}

/// Every province's Abyss Dungeon (`sdLaneRows`): found or collapsing, news to every screen; its next rise its own
/// province's players' alone.
fn sd_lane_rows(src: &Value, now: f64, rows: &mut Rows, host: &dyn TimerHost) {
    let lanes: Vec<&Value> =
        src.pointer("/sd/lanes").and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default();
    let recs: Vec<Option<SdRecord>> = lanes.iter().map(|l| sd_rec(l.get("rec"))).collect();
    for (l, lr) in lanes.iter().zip(&recs) {
        let lp = sd_phase(lr.as_ref(), now);
        let Some(lr) = lr else { continue };
        if !is_safe_integer(lr.s) {
            continue;
        }
        let lname = text(l.get("name")).unwrap_or_else(|| "An Abyss Dungeon".into());
        let lplace = text_at(l, "/site/cityName");
        let province = match text(l.get("province")) {
            Some(p) => host.province_name(num(l.get("lane")), Some(&p)),
            None => String::new(),
        };
        let lwhere = match (&lplace, province.is_empty()) {
            (Some(p), _) => Some(format!("Near {p}")),
            (None, false) => Some(format!("In {province}")),
            _ => None,
        };
        let id = |n: f64| format!("sd:{}", num_str(n));
        match lp {
            "found" => rows.live(
                id(lr.s),
                "super",
                format!("{lname} stands"),
                lr.until,
                lwhere,
                s("Found. It fades away unbeaten when this runs out"),
            ),
            "fell" => {
                rows.live(
                    id(lr.s),
                    "super",
                    format!("{lname} collapses"),
                    lr.fell_at.unwrap_or(f64::NAN) + SD_COLLAPSE_MS,
                    lwhere,
                    s("Its Hour is broken. It collapses when this runs out"),
                );
                rows.shut_last();
            }
            "gone" if l.get("mine").is_some_and(truthy) && lr.next.is_finite() => {
                let rise = sd_rise_not_before(lr, now, &recs);
                if rise > now {
                    rows.coming(
                        id(lr.s + 1.0),
                        "super",
                        "An Abyss Dungeon rises".into(),
                        rise,
                        None,
                        Some(format!("Not before this. Watch {province} for its brass omen")),
                    );
                }
            }
            _ => {}
        }
    }
}

/// JS truthiness of a JSON value.
pub(crate) fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// `eventTimerRows(src)`: every row, live first (soonest end first), then coming (soonest first). None for a source
/// with no finite `now`.
pub fn event_timer_rows(src: &Value, host: &dyn TimerHost) -> Vec<TimerRow> {
    let now = num(src.get("now"));
    if !now.is_finite() {
        return Vec::new();
    }
    let mut rows = Rows(Vec::new());
    let place = |p: &str| src.pointer(p).and_then(Value::as_str).filter(|s| !s.is_empty()).map(String::from);

    // The Oblivion gate: a gate every game day.
    let t = gate_at(now, 0.0);
    let phase = gate_phase(Some(&t), now, host.gate_fell_at(t.day));
    let gate_rows = |rows: &mut Rows, g: &GateTimes, ph: &str, where_: Option<String>| match ph {
        "omen" | "rising" | "sealed" => rows.coming(
            gate_event_id(g.day).unwrap_or_default(),
            "gate",
            "Dagon's Breach opens".into(),
            g.open_at,
            where_,
            s("The omen is in the sky"),
        ),
        "open" => rows.live(
            gate_event_id(g.day).unwrap_or_default(),
            "gate",
            "Dagon's Breach open".into(),
            g.seal_at,
            where_,
            s("Seals when this runs out. Get inside"),
        ),
        "closed" => {
            rows.live(
                gate_event_id(g.day).unwrap_or_default(),
                "gate",
                "Dagon's Breach sealed".into(),
                g.wrath_at,
                where_,
                s("Collapses when this runs out"),
            );
            rows.shut_last();
        }
        _ => {}
    };
    if phase == "quiet" {
        rows.coming(
            gate_event_id(t.day).unwrap_or_default(),
            "gate",
            "Dagon's Breach opens".into(),
            t.open_at,
            None,
            s("Its omen burns in the sky 15 minutes before"),
        );
    } else {
        gate_rows(&mut rows, &t, phase, place("/gate/place").map(|p| format!("Near {p}")));
        rows.coming(
            gate_event_id(t.day + GATE_EVERY_DAYS).unwrap_or_default(),
            "gate",
            "Next Dagon's Breach opens".into(),
            gate_times(t.day + GATE_EVERY_DAYS).open_at,
            None,
            None,
        );
    }
    if src.get("fronts").is_some_and(truthy) {
        rows.0.extend(front_timer_rows(now, host));
    }
    for g in src.get("gates").and_then(Value::as_array).into_iter().flatten() {
        let lane = strict(g.get("lane"));
        let Some(gp) = text(g.get("place")) else { continue };
        if !is_integer(lane) || lane <= 0.0 {
            continue;
        }
        let lt = gate_at(now, lane);
        let ph = gate_phase(Some(&lt), now, host.gate_fell_at(lt.day));
        gate_rows(&mut rows, &lt, ph, Some(format!("Near {gp}")));
    }

    // The sea serpent: every other game day at the dawn watch.
    if let Some(st) = serpent_at(now) {
        let sp = serpent_phase(Some(&st), now, host.serpent_fell_at(st.day));
        let sname = serpent_boss_of(st.day).name;
        let off = place("/serpent/place").map(|p| format!("Off {p}"));
        let id = |d: f64| format!("serpent:{}", num_str(d));
        match sp {
            "quiet" => rows.coming(
                id(st.day),
                "serpent",
                format!("{sname} rises"),
                st.rise_at,
                None,
                s("The harbor bells ring 15 minutes before"),
            ),
            "omen" => rows.coming(
                id(st.day),
                "serpent",
                format!("{sname} rises"),
                st.rise_at,
                off,
                s("The harbor bells are ringing. Its waters are circled on your map"),
            ),
            "rising" | "hunt" | "late" => rows.live(
                id(st.day),
                "serpent",
                format!("{sname} hunts"),
                st.sound_at,
                off,
                s("It dives when this runs out. Sail out to join the hunt"),
            ),
            _ => {}
        }
        if sp != "quiet" {
            let next = st.day + SERPENT_EVERY_DAYS;
            rows.coming(id(next), "serpent", "Next sea serpent rises".into(), serpent_times(next).rise_at, None, None);
        }
    }

    // The Abyss Dungeon: a row once it is found, none before.
    let sd = sd_rec(src.pointer("/sd/rec"));
    let sd_now = sd_phase(sd.as_ref(), now);
    let sd_name = text(src.pointer("/sd/name")).unwrap_or_else(|| "The Abyss Dungeon".into());
    // `place ?? site.cityName`: an empty place stays empty and says no place.
    let sd_place = match src.pointer("/sd/place").filter(|p| !p.is_null()) {
        Some(p) => text(Some(p)),
        None => text_at(src, "/sd/site/cityName"),
    };
    let sd_where = sd_place.map(|p| format!("Near {p}"));
    if let Some(r) = &sd {
        let id = |n: f64| format!("sd:{}", num_str(n));
        match sd_now {
            "found" => rows.live(
                id(r.s),
                "super",
                format!("{sd_name} stands"),
                r.until,
                sd_where,
                s("Found. It fades away unbeaten when this runs out"),
            ),
            "fell" => {
                rows.live(
                    id(r.s),
                    "super",
                    format!("{sd_name} collapses"),
                    r.fell_at.unwrap_or(f64::NAN) + SD_COLLAPSE_MS,
                    sd_where,
                    s("Its Hour is broken. It collapses when this runs out"),
                );
                rows.shut_last();
            }
            "gone" if r.next.is_finite() && r.next > now => rows.coming(
                id(r.s + 1.0),
                "super",
                "An Abyss Dungeon rises".into(),
                r.next,
                None,
                s("Not before this. Watch the Bay for its brass omen"),
            ),
            _ => {}
        }
    }
    sd_lane_rows(src, now, &mut rows, host);

    // The starfall: the rows the star's own law lays, handed in whole.
    for r in src.get("stars").and_then(Value::as_array).into_iter().flatten() {
        if r.get("kind").and_then(Value::as_str) == Some("star") && fin(r.get("at")).is_some() {
            if let Some(row) = TimerRow::from_value(r) {
                rows.0.push(row);
            }
        }
    }

    // The Sky-Ketch, and the station of the province I stand in.
    ketch_rows(now, &mut rows, 0.0);
    let pixel = src.get("pixel").filter(|p| p.is_object());
    if let Some(lane) = pixel.and_then(|p| host.ketch_station_here(strict(p.get("x")), strict(p.get("y")))) {
        ketch_rows(now, &mut rows, lane);
    }

    // An Elite Breach: the company's alone.
    if let Some(el) = src.get("elite").filter(|e| e.is_object()) {
        let op = strict(el.get("op"));
        if op.is_finite() && !el.get("end").is_some_and(truthy) {
            let tm = eg_times(&BreachRec { opened_at: op, end_at: f64::NAN, why: None, woke_at: f64::NAN });
            let what = if el.get("rh").is_some_and(truthy) { "Rehearsal" } else { "Elite Breach" };
            let id = format!("elite:{}", num_str(op));
            let h = el.get("h").filter(|v| !v.is_null()).map_or(0.0, |v| num(Some(v)));
            let until = fin(el.get("until"));
            match until {
                Some(u) if h > 0.0 => {
                    rows.live(id, "elite", format!("Hall {}", js_str(el.get("h"))), u, None, s("Time left"))
                }
                _ if now < tm.open_at => {
                    rows.coming(id, "elite", format!("{what} opens"), tm.open_at, None, s("Your company is called"))
                }
                _ if now < tm.admit_until => rows.live(
                    id,
                    "elite",
                    format!("{what} open"),
                    tm.admit_until,
                    None,
                    s("Answer the call before this runs out"),
                ),
                _ => {}
            }
        }
    }
    if host.board_door() {
        let season = seat::arena_season_of((now / 1000.0).floor());
        rows.coming(
            format!("elite:season:{}", num_str(season)),
            "elite",
            format!("The Spire's season {} ends", num_str(season)),
            seat::arena_season_ends_s(season) * 1000.0,
            None,
            s("Each Descent bracket's top ten hold the title Spire Champion through the next season"),
        );
        for r in rows.0.iter_mut().filter(|r| r.kind == "elite") {
            r.door = Some("board");
        }
    }

    raid_rows(src, now, &mut rows);

    // The raid day: the event clock's day, two real hours.
    let next_day = round(wall_ms_for_classic_minutes((game_day_at(now, 0.0) + 1.0) * GATE_DAY_MINUTES));
    rows.coming(
        "gameday".into(),
        "reset",
        "New bounty hunts and raids".into(),
        next_day,
        None,
        s("New hunts on the bounty board and new town raids"),
    );
    let seats_open = src.get("seatsOpen").is_some_and(truthy);
    rows.coming(
        "daily".into(),
        "reset",
        "Daily reset".into(),
        ((now / DAY_MS).floor() + 1.0) * DAY_MS,
        s("00:00 UTC"),
        Some(format!(
            "Gathering nodes come back. Daily limits reset for rare hides, silver and Court writs{}",
            if seats_open { ", and the Watch" } else { "" }
        )),
    );

    seat_rows(src, now, seats_open, &mut rows);

    let mut out = rows.0;
    js_sort(&mut out, |a, b| by_time(a.live, a.at, b.live, b.at));
    out
}

/// Live first (soonest end first), then coming (soonest first), as the JS's comparator answers it.
pub(crate) fn by_time(a_live: bool, a_at: f64, b_live: bool, b_at: f64) -> f64 {
    if a_live == b_live {
        a_at - b_at
    } else if a_live {
        -1.0
    } else {
        1.0
    }
}

/// `Array.prototype.sort` with a comparator, as V8 sorts a short array: a stable binary insertion sort that reads
/// the comparator's number (NaN as 0). It never panics on a comparator that is no total order (the JS's mix
/// distance and time).
/// shortcut: V8 switches to merging runs past 22 entries; the rows here stay well under that.
pub(crate) fn js_sort<T>(v: &mut [T], cmp: impl Fn(&T, &T) -> f64) {
    for i in 1..v.len() {
        let (mut left, mut right) = (0, i);
        while left < right {
            let mid = left + ((right - left) >> 1);
            if cmp(&v[i], &v[mid]) < 0.0 {
                right = mid;
            } else {
                left = mid + 1;
            }
        }
        v[left..=i].rotate_right(1);
    }
}

/// The town raids: the player's own region's listed whole, the rest one row, the soonest, and how many more.
fn raid_rows(src: &Value, now: f64, rows: &mut Rows) {
    let raids: Vec<&Value> = src
        .get("raids")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|r| {
            r.is_object()
                && fin(r.get("startMs")).is_some()
                && fin(r.get("endMs")).is_some_and(|e| e > now)
                && !r.get("done").is_some_and(truthy)
        })
        .collect();
    let home = text(src.get("region"));
    let mut elsewhere = Vec::new();
    for r in raids {
        let (start, end) = (num(r.get("startMs")), num(r.get("endMs")));
        let region = text(r.get("region"));
        let own = match r.get("home").filter(|h| !h.is_null()) {
            Some(h) => truthy(h),
            None => home.is_some() && region == home,
        };
        if !own {
            elsewhere.push(r);
            continue;
        }
        let name = js_str(r.get("name"));
        let where_ = region.map(|g| format!("In {g}"));
        let who = text(r.get("type")).map(|t| capital(&t));
        let id = format!("raid:{name}:{}", num_str(start));
        if start > now {
            rows.coming(id, "raid", format!("Raid on {name}"), start, where_, who.map(|w| format!("{w} attack")));
        } else {
            rows.live(
                id,
                "raid",
                format!("Raid on {name}"),
                end,
                where_,
                who.map(|w| format!("{w} withdraw when this runs out")),
            );
        }
    }
    if elsewhere.is_empty() {
        return;
    }
    let key = |r: &Value| {
        let start = num(r.get("startMs"));
        if start <= now {
            num(r.get("endMs"))
        } else {
            start
        }
    };
    let next = elsewhere.iter().skip(1).fold(elsewhere[0], |a, r| if key(r) < key(a) { r } else { a });
    let more = elsewhere.len() - 1;
    let rest = (more > 0).then(|| format!("{more} more today across Tamriel"));
    let name = js_str(next.get("name"));
    let title = if home.is_some() { format!("Raids elsewhere: {name}") } else { format!("Next raid: {name}") };
    let where_ = text(next.get("region")).map(|g| format!("In {g}"));
    let id = "raids:elsewhere".to_string();
    if num(next.get("startMs")) <= now {
        rows.live(id, "raid", title, num(next.get("endMs")), where_, rest);
    } else {
        rows.coming(id, "raid", title, num(next.get("startMs")), where_, rest);
    }
}

/// The seat week (for an account the seats are open to) and the week's battles.
fn seat_rows(src: &Value, now: f64, seats_open: bool, rows: &mut Rows) {
    let week = seat::seat_week_of(now);
    let turning_at = seat::seat_week_start_ms(week + 1.0);
    let reckoning_at = turning_at - seat::SEAT_RECKONING_MS;
    if seats_open {
        if seat::seat_muster(now) {
            rows.coming(
                "reckoning".into(),
                "seat",
                "The Reckoning".into(),
                reckoning_at,
                s("Friday 18:00 UTC"),
                s("Pledges lock until the Turning"),
            );
        } else {
            rows.live(
                "reckoning".into(),
                "seat",
                "The Reckoning".into(),
                turning_at,
                s("Pledges are locked"),
                s("Ends at the Turning"),
            );
        }
        rows.coming(
            "turning".into(),
            "seat",
            "The Turning".into(),
            turning_at,
            s("Sunday 18:00 UTC"),
            s("Seats change hands. The Officers' writ budget, the weekly caps and the Tides reset"),
        );
        let zero = src.get("zero").filter(|z| !z.is_null()).map(|z| num(Some(z)));
        if let Some((n, end)) = seat::season_of(week, zero) {
            if let Some(name) = seat::seat_season_name(n) {
                rows.coming(
                    format!("season:{}", num_str(n)),
                    "seat",
                    format!("{} ends", capital(&name)),
                    seat::seat_week_start_ms(end),
                    s("At its last Turning"),
                    None,
                );
            }
        }
    }
    for st in src.get("seats").and_then(Value::as_array).into_iter().flatten() {
        let name = text(st.get("name")).or_else(|| text(st.get("key"))).unwrap_or_else(|| "a seat".into());
        let key = text(st.get("key")).unwrap_or_else(|| name.clone());
        if let Some(b) = st.get("battle").filter(|b| b.is_object()) {
            let starts = fin(b.get("startsAt"));
            if let (Some("scheduled"), Some(starts)) = (b.get("state").and_then(Value::as_str), starts) {
                let start = starts * 1000.0;
                let kind = b.get("kind").and_then(Value::as_str);
                let end = match fin(b.get("endsAt")) {
                    Some(e) => e * 1000.0,
                    None => start + seat::battle_length_ms(kind, st.get("tier").and_then(Value::as_str)),
                };
                let title = match kind {
                    Some("tourney") => format!("Tourney at {name}"),
                    Some("revolt") => format!("Revolt at {name}"),
                    _ => format!("Siege of {name}"),
                };
                let side = |g: Option<&Value>| {
                    match g {
                        Some(o @ Value::Object(m)) if m.get("name").is_some_and(truthy) => Some(seat::guild_words(o)),
                        Some(Value::String(x)) => Some(x.clone()),
                        _ => None,
                    }
                    .filter(|x| !x.is_empty())
                };
                let a = side(b.get("guild"));
                let d = side(b.get("against")).or_else(|| side(st.pointer("/holder/guild")));
                let sides = match (a, d) {
                    (Some(a), Some(d)) => Some(format!("{} against {d}", capital(&a))),
                    (Some(a), None) => Some(capital(&a)),
                    (None, Some(d)) => Some(format!("Against {d}")),
                    _ => None,
                };
                if end > now {
                    let id = format!("battle:{key}");
                    if start > now {
                        let closes =
                            format!("Rosters close {} minutes before", num_str(round(seat::SIGN_CLOSES_MS / 60_000.0)));
                        rows.coming(id, "battle", title, start, sides, Some(closes));
                    } else {
                        rows.live(id, "battle", title, end, sides, s("Under way"));
                    }
                }
            }
        }
        if st.pointer("/holder/edict").and_then(Value::as_str) == Some("royal-tourney") {
            rows.live(
                format!("royal:{key}"),
                "battle",
                format!("Royal Tourney at {name}"),
                turning_at,
                None,
                s("The champion is named at the Turning"),
            );
        }
    }
}

/// `timerText(ms)`: "2d 04h" past a day, "1:05:09" past an hour, "4:07" under it; seconds round up.
pub fn timer_text(ms: f64) -> String {
    let ms = if ms.is_nan() { 0.0 } else { ms };
    let s = (ms / 1000.0).ceil().max(0.0);
    let two = |n: f64| format!("{:0>2}", num_str(n));
    let d = (s / 86400.0).floor();
    let h = ((s % 86400.0) / 3600.0).floor();
    let m = ((s % 3600.0) / 60.0).floor();
    let sec = s % 60.0;
    if d > 0.0 {
        format!("{}d {}h", num_str(d), two(h))
    } else if h > 0.0 {
        format!("{}:{}:{}", num_str(h), two(m), two(sec))
    } else {
        format!("{}:{}", num_str(m), two(sec))
    }
}

/// A calendar moment: year, month (0-11), day of month, weekday (0 Sunday), hours and minutes.
fn civil(ms: f64) -> (i64, usize, i64, usize, i64, i64) {
    let days = (ms / DAY_MS).floor() as i64;
    let in_day = (ms - days as f64 * DAY_MS) as i64 / 60_000;
    // Howard Hinnant's days-to-civil.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, (m - 1) as usize, d, (days + 4).rem_euclid(7) as usize, in_day / 60, in_day % 60)
}

/// `localWhenText(wallMs, todayMs)` in a zone `offset_min` minutes east of UTC (fixed; the JS reads the page's own
/// zone): "18:00" today, "Sun 18:00" within six days, "Sun 18 Oct 18:00" beyond.
pub fn local_when_text(wall_ms: f64, today_ms: f64, offset_min: f64) -> String {
    const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    // A Date past 8.64e15 ms (or NaN) is invalid: its parts read NaN and its names undefined.
    let valid = |ms: f64| ms.abs() <= 8.64e15;
    if !valid(wall_ms) {
        return if wall_ms - today_ms < 6.0 * DAY_MS { "undefined NaN:NaN" } else { "undefined NaN undefined NaN:NaN" }
            .into();
    }
    let shift = offset_min * 60_000.0;
    let (y, mo, d, wd, h, mi) = civil(wall_ms + shift);
    let hm = format!("{h:02}:{mi:02}");
    let same_day = valid(today_ms) && {
        let (ty, tmo, td, ..) = civil(today_ms + shift);
        (y, mo, d) == (ty, tmo, td)
    };
    if same_day {
        hm
    } else if wall_ms - today_ms < 6.0 * DAY_MS {
        format!("{} {hm}", WEEKDAYS[wd])
    } else {
        format!("{} {d} {} {hm}", WEEKDAYS[wd], MONTHS[mo])
    }
}
