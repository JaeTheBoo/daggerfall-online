//! `src/systems/seasonBook.js`: the Season book's model. The realm's season (the Arena's eight weeks) and its boards' rows
//! with the player's standing on each, the Seats' Season when the seats are open, and the Witches' Festival when one
//! is on or coming. The window that draws it is dfo-ui-enhanced's (`enhanced_season`).
//!
//! The festival's dates are the festival law's (dfo-trades `festival`): the host hands in the next one and whether it
//! is open. The model is JSON, as the JS builds it; `src` is the JS's (now, boards, guest, signedIn, doors, sea,
//! zero, seatsOpen).

use serde_json::{json, Value};

use crate::js::{jsmath, to_number, truthy};
use dfo_arena::duel::arena_law::{
    arena_season_day, arena_season_ends_s, arena_season_of, ARENA_SEASON_EPOCH_S, ARENA_SEASON_S,
};
use dfo_seats::seat_law::{season_of, seat_season_name, seat_week_of, seat_week_start_ms, SEASON_MONTHS};
use dfo_tail::revenant::js::{t, Arg};

/// The season's days.
pub const SEASON_BOOK_DAYS: f64 = ARENA_SEASON_S / 86400.0;
/// The rated games and the different foes a season title asks.
pub const SEASON_TITLE_GAMES: f64 = 10.0;
pub const SEASON_TITLE_FOES: f64 = 5.0;

/// The realm's season at a moment (`realmSeasonAt`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RealmSeason {
    pub n: f64,
    pub day: f64,
    pub days: f64,
    pub start_ms: f64,
    pub end_ms: f64,
}

fn n0(x: f64) -> f64 {
    if x.is_nan() {
        0.0
    } else {
        x
    }
}

fn num_or0(v: Option<&Value>) -> f64 {
    n0(to_number(v.filter(|v| !v.is_null())))
}

fn safe_int(x: f64) -> bool {
    x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0
}

/// `realmSeasonAt(nowMs)`.
pub fn realm_season_at(now_ms: f64) -> RealmSeason {
    let s = jsmath::floor(now_ms / 1e3);
    let n = arena_season_of(s);
    let day = if s.is_finite() && s >= ARENA_SEASON_EPOCH_S { arena_season_day(s) } else { 1.0 };
    RealmSeason {
        n,
        day,
        days: SEASON_BOOK_DAYS,
        start_ms: (ARENA_SEASON_EPOCH_S + (n - 1.0) * ARENA_SEASON_S) * 1e3,
        end_ms: arena_season_ends_s(n) * 1e3,
    }
}

/// The Seats' Season at a moment (`seatSeasonAt`).
#[derive(Clone, Debug, PartialEq)]
pub struct SeatSeason {
    pub n: f64,
    pub week: f64,
    pub weeks: f64,
    pub end_ms: f64,
    pub trial: bool,
    pub month: Option<usize>,
    pub numeral: Option<String>,
}

/// `seatSeasonAt(nowMs, zero, open)`: none while the seats are shut or have no first week.
pub fn seat_season_at(now_ms: f64, zero: Option<f64>, open: bool) -> Option<SeatSeason> {
    if !open {
        return None;
    }
    let zero = zero?;
    let week = seat_week_of(now_ms);
    let s = season_of(week, Some(zero))?;
    let numeral = seat_season_name(s.n).and_then(|name| {
        let (_, last) = name.rsplit_once(' ')?;
        (!last.is_empty() && last.chars().all(|c| "IVXLCDM".contains(c))).then(|| last.to_string())
    });
    Some(SeatSeason {
        n: s.n,
        week: week - s.start + 1.0,
        weeks: s.end - s.start,
        end_ms: seat_week_start_ms(s.end),
        trial: s.n == 0.0,
        month: (s.n > 0.0).then(|| ((s.n - 1.0) % 12.0) as usize),
        numeral,
    })
}

/// `seatSeasonTitle(seat)`.
pub fn seat_season_title(seat: &SeatSeason) -> String {
    let Some(m) = seat.month.filter(|_| !seat.trial) else { return t("Season 0", &[]) };
    let month = format!(
        "{}{}",
        SEASON_MONTHS.get(m).copied().unwrap_or(""),
        seat.numeral.as_ref().map_or(String::new(), |n| format!(" {n}"))
    );
    t("Season of {month}", &[("month", Arg::S(month))])
}

fn board_line(src: &Value, b: Option<&Value>, line: fn(&Value) -> Option<String>) -> Value {
    if truthy(src.get("guest")) {
        return json!(t("Add a username to be ranked.", &[]));
    }
    if src.get("signedIn") == Some(&Value::Bool(false)) {
        return json!(t("Sign in to be ranked.", &[]));
    }
    let Some(b) = b.filter(|b| truthy(Some(b))) else { return Value::Null };
    if b.get("state").and_then(Value::as_str) == Some("asking") {
        return json!(t("Reading the board...", &[]));
    }
    if b.get("state").and_then(Value::as_str) != Some("ok") || !truthy(b.get("data")) {
        return json!(t("The board can't be read right now.", &[]));
    }
    json!(line(&b["data"]).unwrap_or_else(|| t("Sign in to be ranked.", &[])))
}

/// The player's Arena standing (`arenaStanding`).
pub fn arena_standing(board: &Value) -> Option<String> {
    let me = board.get("me").filter(|m| truthy(Some(m)))?;
    let pvp = |k: &str| num_or0(me.get("pvp").and_then(|p| p.get(k)));
    let rating = pvp("rating");
    let bouts = pvp("wins") + pvp("losses") + pvp("draws");
    let rank = me.get("rank").and_then(Value::as_f64).filter(|r| safe_int(*r) && *r > 0.0);
    let line = if bouts == 0.0 {
        t("Rating {rating} - no rated bouts yet", &[("rating", Arg::N(rating))])
    } else if let Some(rank) = rank {
        t("#{rank} - rating {rating}", &[("rank", Arg::N(rank)), ("rating", Arg::N(rating))])
    } else {
        t("Rating {rating}", &[("rating", Arg::N(rating))])
    };
    let banner = match me.get("banner").and_then(Value::as_str) {
        Some("red") => Some(t("Red Banner", &[])),
        Some("blue") => Some(t("Blue Banner", &[])),
        _ => None,
    };
    Some(match banner {
        Some(banner) => t(
            "{line} - {points, plural, one {# point} other {# points}} for the {banner}",
            &[("line", Arg::S(line)), ("banner", Arg::S(banner)), ("points", Arg::N(num_or0(me.get("points"))))],
        ),
        None => line,
    })
}

/// The player's best Descent (`spireStanding`).
pub fn spire_standing(data: &Value) -> Option<String> {
    let h = to_number(data.get("best").and_then(|b| b.get("h")));
    Some(if safe_int(h) && h > 0.0 {
        t("Your best Descent: Hall {hall}", &[("hall", Arg::N(h))])
    } else {
        t("No Descent yet this season", &[])
    })
}

/// The player's ladder standing (`ladderStanding`).
pub fn ladder_standing(data: &Value) -> Option<String> {
    let me = data.get("me").filter(|m| truthy(Some(m)))?;
    let games = num_or0(me.get("games"));
    if games == 0.0 {
        return Some(t("No rated games yet", &[]));
    }
    let mut rows: Vec<&Value> =
        data.get("rows").and_then(Value::as_array).map(|r| r.iter().collect()).unwrap_or_default();
    rows.push(data.get("pinned").unwrap_or(&Value::Null));
    let mine = rows.into_iter().find(|r| truthy(r.get("you")));
    let rating = num_or0(me.get("rating"));
    let rank = mine.and_then(|m| m.get("rank")?.as_f64()).filter(|r| safe_int(*r) && *r > 0.0);
    Some(match rank {
        Some(rank) => t(
            "#{rank} - rating {rating} - {games, plural, one {# game} other {# games}}",
            &[("rank", Arg::N(rank)), ("rating", Arg::N(rating)), ("games", Arg::N(games))],
        ),
        None => t(
            "Rating {rating} - {games, plural, one {# game} other {# games}}",
            &[("rating", Arg::N(rating)), ("games", Arg::N(games))],
        ),
    })
}

/// The player's season at sea (`seaStanding`): `figures` the harbourmaster's, for season `n`.
pub fn sea_standing(figures: Option<&Value>, n: f64) -> String {
    let fig = figures.filter(|f| truthy(Some(f)));
    let deepest = fig.map_or(f64::NAN, |f| to_number(f.get("deepest")));
    let legends = fig.map_or(f64::NAN, |f| to_number(f.get("legends")));
    if fig.is_none_or(|f| f.get("n").and_then(Value::as_f64) != Some(n)) || (!(deepest > 0.0) && !(legends > 0.0)) {
        return t("No voyage counted yet this season", &[]);
    }
    t(
        "Deepest: {leagues, plural, one {# league} other {# leagues}} past the Veil - {legends, plural, one {# legend} other {# legends}} ended",
        &[("leagues", Arg::N(n0(jsmath::floor(deepest)))), ("legends", Arg::N(n0(jsmath::floor(legends))))],
    )
}

fn plain_rows(rows: &[(&str, String, String)]) -> Value {
    Value::Array(
        rows.iter()
            .map(|(id, name, about)| json!({ "id": id, "name": name, "about": about, "standing": null, "door": null }))
            .collect(),
    )
}

/// The book's model (`seasonBookModel`). `festival` is the next (or open) Witches' Festival's `(fromMs, toMs)`, and
/// `festival_open` whether it is on now.
pub fn season_book_model(src: &Value, festival: Option<(f64, f64)>, festival_open: bool) -> Value {
    let now = num_or0(src.get("now"));
    let realm = realm_season_at(now);
    let empty = json!({});
    let b = src.get("boards").filter(|v| !v.is_null()).unwrap_or(&empty);
    let doors = src.get("doors");
    let door = |k: &str, extra: bool| -> Value {
        if truthy(doors.and_then(|d| d.get(k))) && extra {
            json!(k)
        } else {
            Value::Null
        }
    };
    let mut sections = vec![json!({
        "id": "realm",
        "title": t("Season {n}", &[("n", Arg::N(realm.n))]),
        "sub": t("Day {day} of {days}", &[("day", Arg::N(realm.day)), ("days", Arg::N(realm.days))]),
        "at": realm.end_ms,
        "atLabel": "ends",
        "lead": t("Every board here starts fresh each season.", &[]),
        "rows": [
            {
                "id": "arena",
                "name": t("The Arena", &[]),
                "about": t("Rated bouts set your season rating. The leader wears Arena Champion, and the banner with more points wears the laurel next season.", &[]),
                "standing": board_line(src, b.get("arena"), arena_standing),
                "door": door("arena", !truthy(src.get("guest"))),
            },
            {
                "id": "spire",
                "name": t("The Spire", &[]),
                "about": t("Each bracket ranks companies by their deepest Descent from Hall 1. The top ten are Spire Champions next season. A new season lets you start from half your deepest Redoubt.", &[]),
                "standing": board_line(src, b.get("spire"), spire_standing),
                "door": door("spire", true),
            },
            {
                "id": "iliac",
                "name": t("Iliac Hand", &[]),
                "about": t("Rated games at the card table. The leader wears Iliac Champion.", &[]),
                "standing": board_line(src, b.get("iliac"), ladder_standing),
                "door": null,
            },
            {
                "id": "gambit",
                "name": t("The King's Gambit", &[]),
                "about": t("Rated games between registered accounts. The leader wears Grandmaster.", &[]),
                "standing": board_line(src, b.get("gambit"), ladder_standing),
                "door": null,
            },
            {
                "id": "sea",
                "name": t("The season's captains", &[]),
                "about": t("The deepest voyage past the Veil and the most legends sunk or taken, on the board at any freeport's harbormaster.", &[]),
                "standing": if truthy(src.get("boards")) { json!(sea_standing(src.get("sea"), realm.n)) } else { Value::Null },
                "door": null,
            },
        ],
        "foot": t(
            "Arena Champion, Iliac Champion and Grandmaster are worn by the leader, once they have {games} rated bouts or games against {foes} different opponents.",
            &[("games", Arg::N(SEASON_TITLE_GAMES)), ("foes", Arg::N(SEASON_TITLE_FOES))],
        ),
    })];
    let zero = src.get("zero").and_then(Value::as_f64);
    if let Some(seat) = seat_season_at(now, zero, truthy(src.get("seatsOpen"))) {
        let mut rows: Vec<(&str, String, String)> = Vec::new();
        if !seat.trial {
            rows.push((
                "crowns",
                t("Crowns and keepers", &[]),
                t(
                    "Each crown's guildmaster earns Crowned in Season {n}. The guildmaster of a guild that holds a seat all Season earns Keeper of its town.",
                    &[("n", Arg::N(seat.n))],
                ),
            ));
            rows.push((
                "ribbon",
                t("The banner ribbon", &[]),
                t("Members of a guild that kept a seat all Season wear its ribbon through the next.", &[]),
            ));
            rows.push((
                "reset",
                t("The turn of the Season", &[]),
                t("Standing drifts halfway back to 50 and every fortification loses a tier. Charters stand.", &[]),
            ));
        }
        rows.push((
            "tides",
            t("Tides", &[]),
            t("Each week every kingdom, the Marches and the Free Lands draw a Tide - a harvest, a plague, raiders - or stay Calm.", &[]),
        ));
        rows.push((
            "chapters",
            t("Guild chapters", &[]),
            t(
                "Every chapter draws an event when the Season opens. In a Schism or a Succession, members back a side.",
                &[],
            ),
        ));
        let lead = if seat.trial {
            t("Season 0 is the beta. When it ends, the seats' war is wiped and no one is crowned. Silver, the Stores and your professions stay.", &[])
        } else {
            t("The guilds' war for the towns. A Season ends at its last Sunday Turning.", &[])
        };
        sections.push(json!({
            "id": "seats",
            "title": t("The Seats: {name}", &[("name", Arg::S(seat_season_title(&seat)))]),
            "sub": t("Week {week} of {weeks}", &[("week", Arg::N(seat.week)), ("weeks", Arg::N(seat.weeks))]),
            "at": seat.end_ms,
            "atLabel": "ends",
            "lead": lead,
            "rows": plain_rows(&rows),
            "foot": t("The Notice Board's Seat tab has the week's standings.", &[]),
        }));
    }
    if let Some((from_ms, to_ms)) = festival {
        let foot = if truthy(src.get("guest")) {
            json!(t("Add a username to join the festival.", &[]))
        } else if src.get("signedIn") == Some(&Value::Bool(false)) {
            json!(t("Sign in to join the festival.", &[]))
        } else {
            Value::Null
        };
        let rows = [
            (
                "cakes",
                t("Soul Cakes", &[]),
                t("Found on foes, the dead and the summoned most often, and in gathering, crafting, looting and at sea. Spend them with the Wyrd Sister outside any tavern. Finds count double on 31 October (UTC) and on in-game nights the dead walk.", &[]),
            ),
            (
                "starfall",
                t("The Starfall", &[]),
                t("Every in-game night, about once a real hour, one coven pulls three stars down near its region's towns. Hold the crater against the waves.", &[]),
            ),
        ];
        sections.push(json!({
            "id": "festival",
            "title": t("The Witches' Festival", &[]),
            "sub": if festival_open { t("On now", &[]) } else { t("Coming", &[]) },
            "at": if festival_open { to_ms } else { from_ms },
            "atLabel": if festival_open { "ends" } else { "opens" },
            "lead": null,
            "rows": plain_rows(&rows),
            "foot": foot,
        }));
    }
    json!({ "sections": sections })
}
