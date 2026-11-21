//! The event board's model (`src/systems/eventBoard.js` eventBoardModel): what a player can still reach, each shared
//! event under way or coming within the soon window, with where it is, how far and which way, and the time left.

use serde::Serialize;
use serde_json::Value;

use super::kinds::{event_board_kinds, event_kind_text};
use super::timers::{by_time, event_timer_rows, fin, js_str, num, text, truthy, TimerHost, TimerRow};
use super::toasts::AnnounceRow;
use super::way::{board_text as bt, event_way, party_text, Way};
use crate::gate::law::{gate_lane_of, gate_times};
use crate::serpent::law::{serpent_boss_of, serpent_times};
use crate::starfall::client::STAR_WARN_MS;
use crate::starfall::law::star_times;

/// `EVENT_SOON_MS`: an event coming is on the board from this long before it starts.
pub const EVENT_SOON_MS: f64 = 15.0 * 60_000.0;
/// `EVENT_BOARD_ROWS`: the board's rows at most on a desk's screen.
pub const EVENT_BOARD_ROWS: usize = 3;
/// `EVENT_BOARD_RAIDS`: the raids among them at most, the nearest.
pub const EVENT_BOARD_RAIDS: usize = 2;
/// `EVENT_RAID_REACH_M`: a raid is announced where the player stands in its region or this near it.
pub const EVENT_RAID_REACH_M: f64 = 25_000.0;

/// One row of the board.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BoardRow {
    pub id: String,
    pub kind: String,
    pub title: String,
    #[serde(rename = "where")]
    pub where_: Option<String>,
    pub detail: Option<String>,
    pub live: bool,
    pub at: f64,
    pub way: Option<Way>,
    /// When it came onto the board by its own law; NaN where unknown.
    pub since: f64,
    pub announce: bool,
}

impl BoardRow {
    /// The row as the announcements read it.
    pub fn announce_row(&self) -> AnnounceRow {
        AnnounceRow {
            id: self.id.clone(),
            kind: self.kind.clone(),
            live: self.live,
            since: self.since,
            announce: self.announce,
        }
    }
}

/// The board: its rows cut to `max`, how many more stand, every row it may show, every row of every kind, and now.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BoardModel {
    pub rows: Vec<BoardRow>,
    pub more: usize,
    pub all: Vec<BoardRow>,
    pub every: Vec<BoardRow>,
    pub now: f64,
}

/// The board's options (`soonMs`, `max`, `raids`).
#[derive(Debug, Clone, Copy)]
pub struct BoardOptions {
    pub soon_ms: f64,
    pub max: usize,
    pub raids: usize,
}

impl Default for BoardOptions {
    fn default() -> Self {
        Self { soon_ms: EVENT_SOON_MS, max: EVENT_BOARD_ROWS, raids: EVENT_BOARD_RAIDS }
    }
}

/// A pair of number fields; anything else is NaN (`Number.isFinite` sees no number in null, a string or a boolean).
fn pixel_of(v: Option<&Value>, x: &str, y: &str) -> Option<(f64, f64)> {
    let v = v.filter(|v| v.is_object())?;
    let n = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
    Some((n(x), n(y)))
}

/// A finite `{ px, py }` pair (`isPixel`).
fn site_of(v: Option<&Value>) -> Option<(f64, f64)> {
    pixel_of(v, "px", "py").filter(|(a, b)| a.is_finite() && b.is_finite())
}

/// The number an id ends on (`gate:812` -> 812), NaN where it has none.
fn id_number(id: &str) -> f64 {
    id.split(':').nth(1).map_or(f64::NAN, |n| num(Some(&Value::String(n.into()))))
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// A raid as the board reads one.
fn raid_row(r: &Value, now: f64, src: &Value, soon_ms: f64) -> BoardRow {
    let me = pixel_of(src.get("pixel"), "x", "y");
    let way = event_way(me, pixel_of(Some(r), "px", "py"));
    let ty = match r.get("type") {
        None | Some(Value::Null) => String::new(),
        v => js_str(v),
    };
    let party = party_text(&ty).map(String::from).or_else(|| Some(capital(&ty)).filter(|p| !p.is_empty()));
    let (start, end) = (num(r.get("startMs")), num(r.get("endMs")));
    let live = start <= now;
    let (n, tg) = (fin(r.get("n")), fin(r.get("tg")));
    let counted = match (live, n, tg) {
        (true, Some(n), Some(tg)) if tg > 0.0 => Some(bt::raid_count(n.min(tg), tg)),
        _ => None,
    };
    let obj = text(r.get("obj"));
    let count = match (&obj, live) {
        (Some(o), true) => {
            Some([Some(o.clone()), counted.clone()].into_iter().flatten().collect::<Vec<_>>().join(" - "))
        }
        _ => counted,
    };
    let name = js_str(r.get("name"));
    let kind_on = if live && obj.is_some() { text(r.get("kind")) } else { None };
    let region = text(r.get("region"));
    let mine = match r.get("home").filter(|h| !h.is_null()) {
        Some(h) => truthy(h),
        None => region.is_some() && region == text(src.get("region")),
    };
    BoardRow {
        id: match r.get("key").filter(|k| truthy(k)) {
            Some(k) => format!("raid:{}", js_str(Some(k))),
            None => format!("raid:{name}:{}", js_str(r.get("startMs"))),
        },
        kind: "raid".into(),
        title: match kind_on {
            Some(k) => bt::raid_kind(&k, &name),
            None => bt::raid(&name),
        },
        detail: count.or_else(|| party.map(|p| if live { bt::raid_live(&p) } else { bt::raid_coming(&p) })),
        where_: region,
        live,
        at: if live { end } else { start },
        since: if live { start } else { start - soon_ms },
        announce: mine || way.as_ref().is_some_and(|w| w.m <= EVENT_RAID_REACH_M),
        way,
    }
}

/// A timer row as the board says it.
fn timer_row(r: &TimerRow, src: &Value) -> BoardRow {
    let me = pixel_of(src.get("pixel"), "x", "y");
    let mut row = BoardRow {
        id: r.id.clone(),
        kind: r.kind.clone(),
        title: r.title.clone(),
        where_: r.where_.clone(),
        detail: r.detail.clone(),
        live: r.live,
        at: r.at,
        way: None,
        since: f64::NAN,
        announce: true,
    };
    let has_where = r.where_.as_deref().is_some_and(|w| !w.is_empty());
    let near_way = |site: Option<(f64, f64)>| site.and_then(|s| event_way(me, Some(s)));
    match r.kind.as_str() {
        "gate" => {
            let n = id_number(&r.id);
            let g = if gate_lane_of(n) != 0.0 && !gate_lane_of(n).is_nan() {
                src.get("gates")
                    .and_then(Value::as_array)
                    .and_then(|gs| gs.iter().find(|x| x.pointer("/site/day").and_then(Value::as_f64) == Some(n)))
            } else {
                src.get("gate").filter(|g| !g.is_null())
            };
            let tm = gate_times(n);
            row.title = (if r.live { bt::gate_open() } else { bt::gate_opens() }).into();
            row.detail = Some((if r.live { bt::gate_live() } else { bt::gate_soon() }).into());
            row.since = if r.live { tm.open_at } else { tm.omen_at };
            if let (true, Some(place)) = (has_where, g.and_then(|g| text(g.get("place")))) {
                row.where_ = Some(bt::near(&place));
                row.way = near_way(site_of(g.and_then(|g| g.get("site"))));
            }
        }
        "serpent" => {
            let day = id_number(&r.id);
            let tm = serpent_times(day);
            let boss = serpent_boss_of(day).name;
            row.title = if r.live { bt::serpent_hunts(boss) } else { bt::serpent_rises(boss) };
            row.detail = Some((if r.live { bt::serpent_live() } else { bt::serpent_soon() }).into());
            row.since = if r.live { tm.rise_at } else { tm.omen_at };
            if let (true, Some(place)) = (has_where, text(src.pointer("/serpent/place"))) {
                row.where_ = Some(bt::off(&place));
                row.way = near_way(site_of(src.pointer("/serpent/site")));
            }
        }
        "super" => {
            let slot = id_number(&r.id);
            let sd = src
                .pointer("/sd/lanes")
                .and_then(Value::as_array)
                .and_then(|ls| ls.iter().find(|x| x.pointer("/rec/s").and_then(Value::as_f64) == Some(slot)))
                .or_else(|| src.get("sd").filter(|s| !s.is_null()));
            let site = sd.and_then(|s| s.get("site"));
            let place = sd
                .and_then(|s| s.get("place").and_then(Value::as_str))
                .or_else(|| site.and_then(|s| s.get("cityName")).and_then(Value::as_str))
                .map(String::from);
            let name =
                sd.and_then(|s| text(s.get("name"))).unwrap_or_else(|| event_kind_text("super").unwrap_or("").into());
            row.title = bt::super_stands(&name);
            row.detail = Some(bt::super_live().into());
            row.since = sd.and_then(|s| fin(s.pointer("/rec/foundAt"))).unwrap_or(f64::NAN);
            if let (true, Some(place)) = (has_where, place.filter(|p| !p.is_empty())) {
                row.where_ = Some(bt::near(&place));
                row.way = near_way(site_of(site));
            }
        }
        "star" => {
            let parts: Vec<f64> =
                r.id.get(5..).unwrap_or("").split('.').map(|p| num(Some(&Value::String(p.into())))).collect();
            let tm = star_times(parts.first().copied().unwrap_or(f64::NAN), parts.get(1).copied().unwrap_or(f64::NAN));
            row.since = if r.live { tm.fall_at } else { tm.fall_at - STAR_WARN_MS };
        }
        _ => {}
    }
    row
}

/// `eventBoardModel(src, { soonMs, max, raids, shown })`. `stars` are the star rows' own pixels by id (the JS reads
/// `px`/`py` off the row the host handed); `shown(kind)` answers whether the player shows a kind.
pub fn event_board_model(
    src: &Value,
    host: &dyn TimerHost,
    o: BoardOptions,
    shown: &dyn Fn(&str) -> bool,
) -> BoardModel {
    let now = num(src.get("now"));
    if !now.is_finite() {
        return BoardModel { rows: Vec::new(), more: 0, all: Vec::new(), every: Vec::new(), now: f64::NAN };
    }
    let has_where = |r: &TimerRow| r.where_.as_deref().is_some_and(|w| !w.is_empty());
    let near = |r: &TimerRow| r.live || (has_where(r) && r.at - now <= o.soon_ms);
    let kinds = event_board_kinds();
    let mut no_raids = src.clone();
    if let Some(m) = no_raids.as_object_mut() {
        m.insert("raids".into(), Value::Null);
    }
    let star_rows: Vec<&Value> =
        src.get("stars").and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default();
    let mut timers = Vec::new();
    for r in event_timer_rows(&no_raids, host) {
        if r.kind == "raid" || !kinds.contains(&r.kind.as_str()) || r.shut == Some(true) || !near(&r) {
            continue;
        }
        let mut row = timer_row(&r, src);
        if r.kind == "star" && has_where(&r) {
            let me = pixel_of(src.get("pixel"), "x", "y");
            let own = star_rows.iter().find(|s| s.get("id").and_then(Value::as_str) == Some(r.id.as_str()));
            row.way = own.and_then(|s| site_of(Some(s))).and_then(|p| event_way(me, Some(p)));
        }
        timers.push(row);
    }
    let mut raid_rows: Vec<BoardRow> = src
        .get("raids")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|r| {
            r.is_object()
                && r.get("name").is_some_and(Value::is_string)
                && fin(r.get("startMs")).is_some_and(|s| s - now <= o.soon_ms)
                && fin(r.get("endMs")).is_some_and(|e| e > now)
                && !r.get("done").is_some_and(truthy)
        })
        .map(|r| raid_row(r, now, src, o.soon_ms))
        .collect();
    // the nearest where the player's place is known, else the soonest
    dfo_js::sort_by(&mut raid_rows, |a, b| match (&a.way, &b.way) {
        (Some(x), Some(y)) => x.m - y.m,
        _ => a.at - b.at,
    });
    let by_time = |a: &BoardRow, b: &BoardRow| by_time(a.live, a.at, b.live, b.at);
    let mut every: Vec<BoardRow> = timers.iter().chain(&raid_rows).cloned().collect();
    dfo_js::sort_by(&mut every, by_time);
    let on = |r: &&BoardRow| shown(&r.kind);
    let mut rows: Vec<BoardRow> =
        timers.iter().filter(on).chain(raid_rows.iter().filter(on).take(o.raids)).cloned().collect();
    dfo_js::sort_by(&mut rows, by_time);
    let all: Vec<BoardRow> = every.iter().filter(on).cloned().collect();
    let more = all.len() - o.max.min(rows.len());
    rows.truncate(o.max);
    BoardModel { rows, more, all, every, now }
}
