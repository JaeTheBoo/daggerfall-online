//! What the Arena window says (`src/systems/arena/arenaBoard.js`): every page of it - the header, Bouts, Ladder, Team,
//! Leaderboards, Records, Rules - built from the save (or, online, the service's board and the hall), the clock and
//! the gate's state. The pages are view models in JSON's shape (the window draws them as data); the service's board,
//! the hall and a private session come in as the JSON the wire carries.

use super::book::{book_lines, exhibition_card};
use super::fighters::{fighter_identity, NameDraw};
use super::js::{self, num_str};
use super::ladder::{
    arena_ladder_restore, enemy_display_name, enemy_level, exhibition_for, hall_of_champions, hour_index_of,
    ladder_title, ladder_titles, new_arena_ladder, next_ladder_bout, ArenaLadder, Opp, BOUTS_PER_TIER, BOUT_PURSE,
    CHAMPION_PURSE, EXHIBITION_HOURS, LADDER_TIERS, TIER_COUNT,
};
use super::league::{
    date_from_classic_minutes, laurel_banner, laurel_worn, league_roster, league_standings, roll_league,
    roster_grand_champions, season_day_of, season_of, ArenaLeague, Standings, BANNERS, MINUTES_PER_DAY,
};
use super::replay::arena_replays_restore;
use super::text::{self, online as o, teams as t, window as w};
use serde_json::{json, Map, Value};

/// `ARENA_PAGES`: the window's pages, in their order on the tab bar.
pub const ARENA_PAGES: [&str; 6] = ["bouts", "ladder", "team", "boards", "records", "rules"];
/// `ARENA_BOARDS`: the leaderboards, in their order.
pub const ARENA_BOARDS: [&str; 4] = ["pve", "fast", "pvp", "team"];
/// `BOARD_TOP`: rows a board shows before the player's own is pinned under it.
pub const BOARD_TOP: usize = 10;
const FIT: f64 = 0.5;
/// The month names (`monthNames()`, the game's own English).
pub const MONTH_NAMES: [&str; 12] = [
    "Morning Star",
    "Sun's Dawn",
    "First Seed",
    "Rain's Hand",
    "Second Seed",
    "Midyear",
    "Sun's Height",
    "Last Seed",
    "Hearthfire",
    "Frostfall",
    "Sun's Dusk",
    "Evening Star",
];

// ── JSON helpers (the JS's `??`, `${}` and truthiness over the wire's values) ─────────────────────────────────────
fn get<'a>(v: Option<&'a Value>, k: &str) -> Option<&'a Value> {
    v.and_then(|v| v.get(k)).filter(|x| !x.is_null())
}
fn tpl(v: Option<&Value>) -> String {
    match v {
        None => "undefined".into(),
        Some(Value::Null) => "null".into(),
        Some(x) => js::string_of(x),
    }
}
fn truthy(v: Option<&Value>) -> bool {
    js::truthy(v)
}
fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(0.0)
}
fn tier_of(v: Option<&Value>) -> &'static str {
    v.and_then(Value::as_f64)
        .filter(|x| x.fract() == 0.0 && *x >= 0.0 && *x < TIER_COUNT as f64)
        .map_or("", |x| text::TIERS[x as usize])
}
fn bstr(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str).filter(|b| *b == "red" || *b == "blue")
}

/// `opponentLine(list)`: "Thief, level 1" - a ladder opponent as the window bills it.
pub fn opponent_line(list: &[Opp]) -> String {
    list.iter()
        .map(|op| {
            let kind = enemy_display_name(op.mobile).unwrap_or(w::FIGHTER);
            match op.level.or_else(|| enemy_level(op.mobile)).filter(|&l| l != 0) {
                Some(l) => w::opponent(kind, l),
                None => kind.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(w::AND)
}
/// `arenaDate(gameMinutes)`: "14 First Seed, 3E 405".
pub fn arena_date(game_minutes: f64) -> String {
    let g = if game_minutes.is_nan() { 0.0 } else { game_minutes.floor() };
    if g == f64::INFINITY {
        // JS's date of an infinite clock: a NaN day and month, an Infinity year
        return "NaN undefined, 3E Infinity".into();
    }
    let d = date_from_classic_minutes(0f64.max(g));
    format!("{} {}, 3E {}", d.day + 1, MONTH_NAMES.get(d.month as usize).copied().unwrap_or("undefined"), d.year)
}
fn hh(h: i64) -> String {
    format!("{:02}:00", h % 24)
}
fn act(a: &str, label: &str, why: Option<&str>) -> Value {
    json!({ "act": a, "label": label, "why": why })
}

/// The window's inputs offline (`arenaBoard(o)`'s `o`).
pub struct BoardIn<'a> {
    /// The save's ladder.
    pub ladder: ArenaLadder,
    /// The save's league.
    pub league: ArenaLeague,
    /// The game's clock.
    pub game_minutes: f64,
    /// The player's name.
    pub name: String,
    /// The player stands at the gate.
    pub at_gate: bool,
    /// The names on the city's sand now.
    pub on_sand: bool,
    /// The player's share of health.
    pub health_share: f64,
    /// The purse.
    pub gold: f64,
    /// The hour whose exhibition stands on a floor here.
    pub live_hour: Option<i64>,
    /// That bout's fight has begun.
    pub begun: bool,
    /// The save's replays (any shape).
    pub replays: Value,
    /// The arena online's model (`board`, `hall`, `guest`, `busy`, `inSession`, `now`, `session`, `away`, `shutWhy`,
    /// `nowS`), or `None` offline.
    pub online: Option<Value>,
    /// The wall clock, unix seconds, for a pending board with no `nowS` of its own.
    pub wall_now_s: f64,
    /// The name drawer.
    pub draw: &'a mut NameDraw<'a>,
}

/// `arenaHeader(o)`: who the arena calls you, your banner and laurel, the season, your record and purse.
pub fn arena_header(ladder: &ArenaLadder, league: &ArenaLeague, gm: f64, name: &str) -> Value {
    let l = ladder.restored();
    let g = roll_league(league, gm);
    let st = league_standings(&g, gm);
    json!({
        "name": if name.is_empty() { w::YOU } else { name },
        "title": ladder_title(&l),
        "banner": g.team,
        "laurel": laurel_worn(&g, gm),
        "season": w::season_line(st.season, st.day),
        "record": w::record_line(l.record.wins, l.record.losses),
        "purses": l.record.purses,
        "owed": g.book.owed,
    })
}

/// `boutsPage(o)`: the exhibition of the hour (or the next), the players' bouts, and the next ladder bout.
#[allow(clippy::too_many_arguments)]
pub fn bouts_page(
    ladder: &ArenaLadder,
    league: &ArenaLeague,
    game_minutes: f64,
    at_gate: bool,
    on_sand: bool,
    health_share: f64,
    gold: f64,
    live_hour: Option<i64>,
    begun: bool,
    draw: &mut NameDraw,
) -> Value {
    let mut cards = Vec::new();
    let gm = 0f64.max(if game_minutes.is_nan() { 0.0 } else { game_minutes.floor() });
    let mut ex = exhibition_for(gm);
    let now = ex.as_ref().is_some_and(|e| e.open || live_hour == Some(e.hour));
    // an infinite clock has no next hour: JS's Infinity finds no exhibition
    if !now && gm / 60.0 < 9.0e18 {
        let mut h = hour_index_of(gm) + 1;
        let mut k = 0;
        while k < 48 && !EXHIBITION_HOURS.contains(&(h % 24)) {
            h += 1;
            k += 1;
        }
        ex = exhibition_for((h * 60) as f64);
    }
    if let Some(ex) = &ex {
        let book = exhibition_card(&league.book, ex, gold, now && begun, at_gate, draw);
        let fighters: Vec<Value> = (0..2)
            .map(|i| {
                let who = fighter_identity(f64::from(ex.seed), i as i64, ex.opponents[i].mobile, draw);
                json!({
                    "name": who.name,
                    "billing": if who.beast { who.billing.clone() } else { format!("{}, {}", who.home, who.epithet) },
                    "banner": if i == 0 { "red" } else { "blue" },
                    "kind": opponent_line(&[ex.opponents[i]]),
                    "record": book.records[i],
                    "odds": book.odds[i],
                    "favourite": book.favourite == i as i64,
                })
            })
            .collect();
        let at = hh(hour_index_of(ex.starts_at as f64));
        let watch_why = if !now {
            Some(w::why_not_yet(&at))
        } else if !at_gate {
            Some(w::WHY_GATE.to_string())
        } else {
            None
        };
        cards.push(json!({
            "key": "exhibition",
            "kind": "exhibition",
            "title": w::exhibition_title(&at),
            "state": if now { if live_hour == Some(ex.hour) || on_sand { w::ON_SAND.to_string() } else { w::OPEN_NOW.to_string() } } else { w::opens_at(&at) },
            "tier": text::TIERS[ex.tier as usize],
            "fighters": fighters,
            "hour": ex.hour,
            "beasts": ex.beasts,
            "acts": [act("watch", w::WATCH, watch_why.as_deref()), act("wager", w::WAGER, book.why.as_deref())],
            "wager": book.wager,
            "lines": book.lines,
            "stakes": book.stakes,
        }));
    }
    cards.push(json!({
        "key": "players", "kind": "players", "title": w::PLAYERS_TITLE, "state": w::ONLINE_ONLY,
        "fighters": [], "acts": [], "lines": [w::PLAYERS_LINE],
    }));
    match next_ladder_bout(ladder) {
        Some(next) => {
            let fit = health_share >= FIT;
            let why = if !at_gate {
                Some(w::WHY_GATE)
            } else if !fit {
                Some(w::WHY_HURT)
            } else {
                None
            };
            cards.push(json!({
                "key": "ladder",
                "kind": "ladder",
                "title": w::ladder_title(&next.tier_name, &next.label),
                "state": if next.grand { w::GRAND_BOUT } else if next.champion { w::CHAMP_BOUT } else { w::LADDER_BOUT },
                "tier": next.tier_name,
                "fighters": [],
                "opponents": opponent_line(&next.opponents),
                "purse": next.purse,
                "beasts": next.beasts,
                "free": next.free,
                "acts": [act("fight", w::FIGHT, why)],
                "lines": [w::purse_line(next.purse)],
            }));
        }
        None => cards.push(json!({
            "key": "ladder", "kind": "ladder", "title": w::LADDER_DONE_TITLE, "state": text::TITLES[TIER_COUNT - 1],
            "fighters": [], "acts": [], "lines": [text::herald::LADDER_DONE],
        })),
    }
    let owed = roll_league(league, gm).book.owed;
    json!({ "cards": cards, "owed": owed, "bookLines": book_lines(&league.book) })
}

/// `ladderPage({ ladder })`: the ten tiers as a column, what is cleared, where you stand.
pub fn ladder_page(ladder: &ArenaLadder) -> Value {
    let l = ladder.restored();
    let next = next_ladder_bout(&l);
    let tiers: Vec<Value> = LADDER_TIERS
        .iter()
        .enumerate()
        .map(|(i, tr)| {
            let cleared = l.champs[i] || (l.grand && i == TIER_COUNT - 1);
            let current = !l.grand && l.tier == i as i64;
            let state = if cleared {
                "cleared"
            } else if current {
                "current"
            } else if (i as i64) < l.tier {
                "cleared"
            } else {
                "locked"
            };
            let bouts: Vec<Value> = tr
                .bouts
                .iter()
                .enumerate()
                .map(|(k, b)| {
                    json!({
                        "label": text::bout_label(k as i64 + 1),
                        "opponents": opponent_line(b),
                        "won": state == "cleared" || (current && l.won > k as i64),
                        "next": next.as_ref().is_some_and(|n| current && !n.champion && n.bout == k as i64),
                    })
                })
                .collect();
            json!({
                "n": i + 1,
                "name": text::TIERS[i],
                "title": text::TITLES[i],
                "state": state,
                "beasts": tr.beasts,
                "free": tr.free,
                "bouts": bouts,
                "champion": {
                    "label": if i == TIER_COUNT - 1 { text::GRAND_LABEL } else { text::CHAMP_LABEL },
                    "opponents": opponent_line(tr.champion),
                    "beaten": cleared,
                    "next": next.as_ref().is_some_and(|n| current && n.champion),
                },
                "purse": BOUT_PURSE[i],
                "champPurse": CHAMPION_PURSE[i],
                "won": if current { l.won } else if cleared { BOUTS_PER_TIER } else { 0 },
            })
        })
        .collect();
    json!({
        "tiers": tiers,
        "current": if l.grand { TIER_COUNT as i64 - 1 } else { l.tier },
        "grand": l.grand,
        "titles": ladder_titles(&l),
        "next": next.map(|n| json!({ "tier": n.tier_name, "label": n.label, "purse": n.purse, "opponents": opponent_line(&n.opponents) })),
    })
}

/// `topWithYou(rows)`: the rows ranked, the top shown, the player's own pinned under them when not among them.
fn top_with_you(mut rows: Vec<Map<String, Value>>, top: usize) -> Value {
    for (i, r) in rows.iter_mut().enumerate() {
        r.insert("rank".into(), json!(i + 1));
    }
    let total = rows.len();
    let me = rows.iter().position(|r| r.get("you") == Some(&Value::Bool(true)));
    let pinned = me.filter(|&i| i >= top).map(|i| Value::Object(rows[i].clone())).unwrap_or(Value::Null);
    let shown: Vec<Value> = rows.into_iter().take(top).map(Value::Object).collect();
    json!({ "rows": shown, "pinned": pinned, "total": total })
}
fn obj(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}
fn merge(mut a: Value, b: Value) -> Value {
    if let (Some(am), Value::Object(bm)) = (a.as_object_mut(), b) {
        for (k, v) in bm {
            am.insert(k, v);
        }
    }
    a
}
fn sv(r: &Map<String, Value>, k: &str) -> f64 {
    r.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}
fn ss<'a>(r: &'a Map<String, Value>, k: &str) -> &'a str {
    r.get(k).and_then(Value::as_str).unwrap_or("")
}
fn cmpf(a: f64, b: f64) -> std::cmp::Ordering {
    a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
}

fn team_lines(team: Option<&str>, st: &Standings, laurel: Option<&str>) -> Vec<String> {
    let mut out = Vec::new();
    out.push(match st.leader.as_deref() {
        Some(l) => t::leads(t::name(l)),
        None => t::LEVEL.into(),
    });
    if let Some(l) = laurel {
        out.push(t::laurel(t::name(l)));
    }
    match team {
        Some(tm) => {
            out.push(t::under(t::the(tm).unwrap_or("")));
            out.push(t::given(st.given));
        }
        None => {
            out.push(t::NONE.into());
            out.push(w::JOIN_WHERE.into());
        }
    }
    out
}
/// `teamPage(o)`: your banner, its season, the laurel, your points, and the roster's top ten.
pub fn team_page(ladder: &ArenaLadder, league: &ArenaLeague, gm: f64, name: &str, draw: &mut NameDraw) -> Value {
    let g = roll_league(league, gm);
    let st = league_standings(&g, gm);
    let day = season_day_of(gm);
    let roster = league_roster(g.season.unwrap_or(0), day as f64, draw);
    let l = ladder.restored();
    let laurel = laurel_banner(&g, gm);
    let banners: Vec<Value> = BANNERS
        .iter()
        .map(|&b| {
            let mut rows: Vec<Map<String, Value>> = roster
                .iter()
                .filter(|f| f.banner == b)
                .map(|f| {
                    obj(json!({
                        "id": f.id, "name": f.name, "home": f.home, "banner": f.banner, "title": f.title,
                        "tier": if f.climb.grand { TIER_COUNT as i64 } else { f.climb.tier },
                        "wins": f.climb.wins, "losses": f.climb.losses, "points": f.climb.points, "you": false,
                    }))
                })
                .collect();
            if g.team.as_deref() == Some(b) {
                rows.push(obj(json!({
                    "id": "you",
                    "name": if name.is_empty() { w::YOU } else { name },
                    "home": "",
                    "banner": b,
                    "title": ladder_title(&l),
                    "tier": if l.grand { TIER_COUNT as i64 } else { l.tier },
                    "wins": g.bouts.iter().filter(|x| x.won && x.team.as_deref() == Some(b)).count(),
                    "losses": g.bouts.iter().filter(|x| !x.won && x.team.as_deref() == Some(b)).count(),
                    "points": g.points.of(b),
                    "you": true,
                })));
            }
            rows.sort_by(|x, y| {
                cmpf(sv(y, "points"), sv(x, "points"))
                    .then(cmpf(sv(y, "tier"), sv(x, "tier")))
                    .then(cmpf(sv(x, "losses"), sv(y, "losses")))
                    .then(js::locale_cmp(ss(x, "name"), ss(y, "name")))
            });
            let n = rows.len();
            merge(
                json!({
                    "banner": b, "name": t::name(b), "motto": t::motto(b), "lore": t::lore(b),
                    "points": if b == "red" { st.red } else { st.blue }, "laurel": laurel.as_deref() == Some(b), "fighters": n,
                }),
                top_with_you(rows, BOARD_TOP),
            )
        })
        .collect();
    let total = st.red + st.blue;
    json!({
        "joined": g.team,
        "season": st.season,
        "day": day,
        "standings": {
            "red": st.red, "blue": st.blue, "leader": st.leader,
            "redShare": if total > 0 { js::round((st.red as f64 / total as f64) * 1000.0) / 1000.0 } else { 0.5 },
        },
        "laurel": laurel,
        "laurelYou": laurel_worn(&g, gm),
        "given": st.given,
        "boutsFor": g.team.as_deref().map_or(0, |tm| g.bouts.iter().filter(|b| b.team.as_deref() == Some(tm) && b.won).count()),
        "left": g.left,
        "banners": banners,
        "lines": team_lines(g.team.as_deref(), &st, laurel.as_deref()),
    })
}

/// `boardsPage(o)`: the leaderboards offline - highest rank, fastest Grand Champion, the PvP note, the banners.
pub fn boards_page(ladder: &ArenaLadder, league: &ArenaLeague, gm: f64, name: &str, draw: &mut NameDraw) -> Value {
    let g = roll_league(league, gm);
    let l = ladder.restored();
    let day = season_day_of(gm);
    let roster = league_roster(g.season.unwrap_or(0), day as f64, draw);
    let me = if name.is_empty() { w::YOU } else { name };
    let n10 = TIER_COUNT as i64;
    let my_tier = if l.grand { n10 } else { l.champs.iter().filter(|c| **c).count() as i64 };
    let my_days = match (l.grand, g.grand_at, g.first_bout_at) {
        (true, Some(ga), Some(fb)) => Some(1f64.max(((ga - fb) as f64 / MINUTES_PER_DAY as f64).ceil()) as i64),
        _ => None,
    };
    struct Pve {
        name: String,
        home: String,
        banner: Option<String>,
        title: Option<String>,
        reached: i64,
        wins: i64,
        losses: i64,
        days: Option<i64>,
        you: bool,
    }
    let mut pve_rows: Vec<Pve> = roster
        .iter()
        .map(|f| Pve {
            name: f.name.clone(),
            home: f.home.clone(),
            banner: Some(f.banner.into()),
            title: f.title.map(Into::into),
            reached: if f.climb.grand { n10 } else { f.climb.champs },
            wins: f.climb.wins,
            losses: f.climb.losses,
            days: f.days,
            you: false,
        })
        .collect();
    if l.record.wins + l.record.losses > 0 || g.team.is_some() {
        pve_rows.push(Pve {
            name: me.into(),
            home: String::new(),
            banner: g.team.clone(),
            title: ladder_title(&l).map(Into::into),
            reached: my_tier,
            wins: l.record.wins,
            losses: l.record.losses,
            days: my_days,
            you: true,
        });
    }
    pve_rows.sort_by(|a, b| {
        b.reached
            .cmp(&a.reached)
            .then(if a.reached == n10 {
                a.days.unwrap_or(1_000_000_000).cmp(&b.days.unwrap_or(1_000_000_000))
            } else {
                std::cmp::Ordering::Equal
            })
            .then(b.wins.cmp(&a.wins))
            .then(a.losses.cmp(&b.losses))
            .then(js::locale_cmp(&a.name, &b.name))
    });
    let reached_line =
        |n: i64| if n >= n10 { w::ALL_TEN.to_string() } else { w::cleared(n + 1, text::TIERS[n as usize]) };
    let pve = top_with_you(
        pve_rows
            .iter()
            .map(|r| {
                obj(json!({
                    "name": r.name, "home": r.home, "banner": r.banner, "you": r.you,
                    "cells": [r.title.clone().unwrap_or_else(|| w::NO_TITLE.into()), reached_line(r.reached), w::wl(r.wins, r.losses)],
                }))
            })
            .collect(),
        BOARD_TOP,
    );
    struct Fast {
        name: String,
        home: String,
        banner: Option<String>,
        days: i64,
        season: i64,
        you: bool,
    }
    let mut fast_rows: Vec<Fast> = roster_grand_champions(&g, gm, draw)
        .into_iter()
        .map(|c| Fast {
            name: c.name,
            home: c.home,
            banner: Some(c.banner.into()),
            days: c.days.unwrap_or(0),
            season: c.season,
            you: false,
        })
        .collect();
    if let Some(d) = my_days {
        fast_rows.push(Fast {
            name: me.into(),
            home: String::new(),
            banner: g.team.clone(),
            days: d,
            season: g.grand_at.map_or(g.season.unwrap_or(0), |ga| date_from_classic_minutes(ga as f64).year),
            you: true,
        });
    }
    fast_rows.sort_by(|a, b| a.days.cmp(&b.days).then(b.season.cmp(&a.season)).then(js::locale_cmp(&a.name, &b.name)));
    let fast = top_with_you(
        fast_rows
            .iter()
            .map(|r| {
                obj(json!({ "name": r.name, "home": r.home, "banner": r.banner, "you": r.you,
                    "cells": [w::days(r.days), w::season_short(r.season)] }))
            })
            .collect(),
        BOARD_TOP,
    );
    let st = league_standings(&g, gm);
    let mut team_rows = vec![json!({
        "name": w::season_short(st.season),
        "banner": st.leader,
        "you": false,
        "cells": [
            st.red.to_string(), st.blue.to_string(),
            st.leader.as_deref().map_or_else(|| t::LEVEL.to_string(), |ld| w::leading(t::short(ld))),
            g.team.as_deref().map_or(w::NONE, t::short),
        ],
    })];
    for s in &g.seasons {
        team_rows.push(json!({
            "name": w::season_short(s.season),
            "banner": s.winner,
            "you": false,
            "cells": [
                s.red.to_string(), s.blue.to_string(),
                s.winner.as_deref().map_or_else(|| w::LEVEL_SHORT.to_string(), |x| w::won(t::short(x))),
                s.mine.as_deref().map_or(w::NONE, t::short),
            ],
        }));
    }
    for (i, r) in team_rows.iter_mut().enumerate() {
        r["rank"] = json!(i + 1);
    }
    let fast_empty = if fast["rows"].as_array().is_some_and(|a| !a.is_empty()) { "" } else { w::boards::FAST_NONE };
    let n_team = team_rows.len();
    json!({
        "pve": merge(json!({ "title": w::boards::PVE, "sub": w::boards::PVE_SUB, "cols": w::cols::PVE }), merge(pve, json!({ "empty": "" }))),
        "fast": merge(json!({ "title": w::boards::FAST, "sub": w::boards::FAST_SUB, "cols": w::cols::FAST }), merge(fast, json!({ "empty": fast_empty }))),
        "pvp": { "title": w::boards::PVP, "sub": w::boards::PVP_SUB, "cols": w::cols::PVP, "rows": [], "pinned": null, "total": 0, "empty": w::boards::PVP_NONE },
        "team": { "title": w::boards::TEAM, "sub": w::boards::TEAM_SUB, "heads": [w::SEASON], "cols": w::cols::TEAM, "rows": team_rows, "pinned": null, "total": n_team, "empty": "" },
    })
}

/// `recordsPage(o)`: your record, your last twenty bouts (with a kept replay's press), and your wagers.
pub fn records_page(ladder: &ArenaLadder, league: &ArenaLeague, gm: f64, replays: &Value, at_gate: bool) -> Value {
    let l = ladder.restored();
    let g = roll_league(league, gm);
    let r = &l.record;
    let fought = r.wins + r.losses;
    let stat = |k: &str, v: String| json!({ "k": k, "v": v });
    let stats = vec![
        stat(w::stat::WINS, r.wins.to_string()),
        stat(w::stat::LOSSES, r.losses.to_string()),
        stat(
            w::stat::SHARE,
            if fought > 0 {
                format!("{}%", num_str(js::round((r.wins as f64 / fought as f64) * 100.0)))
            } else {
                "-".into()
            },
        ),
        stat(w::stat::YIELDS, r.yields.to_string()),
        stat(w::stat::FALLS, r.falls.to_string()),
        stat(w::stat::RINGOUTS, r.ringouts.to_string()),
        stat(w::stat::STREAK, r.streak.to_string()),
        stat(w::stat::BEST, r.best.to_string()),
        stat(w::stat::PURSES, w::gold(r.purses)),
        stat(w::stat::CHAMPIONS, l.champs.iter().filter(|c| **c).count().to_string()),
    ];
    let kept = arena_replays_restore(replays);
    let bouts: Vec<Value> = g
        .bouts
        .iter()
        .map(|b| {
            let how = if b.how == "draw" { w::how("draw").unwrap_or("") } else { w::how(&b.how).unwrap_or("") };
            let replay = kept
                .iter()
                .position(|k| k.at == b.at && k.next.as_ref().map_or(-1, |n| n.tier) == b.tier)
                .map(|i| json!({ "act": "replay", "label": text::replay::PRESS, "i": i, "why": if at_gate { "" } else { w::WHY_GATE } }));
            json!({
                "when": arena_date(b.at as f64),
                "tier": text::TIERS[b.tier as usize],
                "label": if b.grand { text::GRAND_LABEL } else if b.champion { text::CHAMP_LABEL } else { &b.label },
                "opp": if b.opp.is_empty() { w::FIGHTER } else { &b.opp },
                "result": if b.how == "draw" { w::DREW } else if b.won { w::WON_WORD } else { w::LOST_WORD },
                "won": b.won,
                "draw": b.how == "draw",
                "how": how,
                "purse": b.purse,
                "points": b.points,
                "banner": b.team,
                "replay": replay,
            })
        })
        .collect();
    let empty = if bouts.is_empty() { w::NO_BOUTS } else { "" };
    json!({
        "stats": stats,
        "bouts": bouts,
        "title": ladder_title(&l),
        "titles": ladder_titles(&l),
        "empty": empty,
        "wagers": book_lines(&g.book),
    })
}

/// `rulesPage()`: the arena's law, section by section.
pub fn rules_page() -> Vec<Value> {
    w::RULES.iter().map(|(head, lines)| json!({ "head": head, "lines": lines })).collect()
}

// ── ONLINE ───────────────────────────────────────────────────────────────────────────────────────────────────

/// `billed(b)`: a fighter the service or the hall bills, as a row or a card names one.
fn billed(b: Option<&Value>) -> Value {
    if !truthy(b) {
        return Value::Null;
    }
    let pick = |a: &str, z: &str| get(b, a).or_else(|| get(b, z)).cloned().unwrap_or(Value::Null);
    let name = get(b, "n").or_else(|| get(b, "name")).cloned().unwrap_or(json!(""));
    json!({ "name": name, "rating": pick("r", "rating"), "banner": pick("b", "banner"), "title": pick("t", "title") })
}

/// `onlineCards({ hall, me, guest, busy, inSession, now })`: the bouts on the sand to watch, and the challenge.
pub fn online_cards(
    hall: Option<&Value>,
    me: Option<&Value>,
    guest: bool,
    busy: bool,
    in_session: bool,
    now: f64,
) -> [Value; 2] {
    let busy_why = if in_session { o::PRIV_IN } else { o::WHY_BUSY };
    let empty = Vec::new();
    let live: Vec<Value> = get(hall, "live")
        .and_then(Value::as_array)
        .unwrap_or(&empty)
        .iter()
        .map(|b| {
            let kind = b.get("kind");
            let tier = get(Some(b), "tier").cloned().unwrap_or(json!(0));
            let title = match kind.and_then(Value::as_str) {
                Some("ex") => o::live_exhibition(tier_of(Some(&tier))),
                Some("pve") => o::live_ladder(tier_of(Some(&tier))),
                _ if b.get("u").and_then(Value::as_f64) == Some(1.0) => o::LIVE_CASUAL.into(),
                _ => o::LIVE_PLAYERS.into(),
            };
            json!({
                "o": b.get("o"),
                "kind": kind,
                "title": title,
                "a": billed(b.get("a")),
                "b": billed(b.get("b")),
                "watching": o::watching(&tpl(Some(get(Some(b), "sp").unwrap_or(&json!(0))))),
                "acts": [act("spectate", w::WATCH, busy.then_some(busy_why))],
            })
        })
        .collect();
    let n_live = live.len() as i64;
    let players = json!({
        "key": "players", "kind": "players", "title": o::LIVE_TITLE, "state": n_live.to_string(),
        "fighters": [], "live": live, "acts": [],
        "lines": [if n_live > 0 { o::live_line(n_live) } else { o::NO_LIVE.into() }],
    });
    let st: String = if get(hall, "status").and_then(Value::as_str) != Some("open") {
        "off".into()
    } else {
        get(hall, "queue").map_or_else(|| "idle".into(), js::string_of)
    };
    let why = if st == "off" {
        Some(o::WHY_OFFLINE)
    } else if guest {
        Some(o::WHY_GUEST)
    } else if busy {
        Some(busy_why)
    } else {
        None
    };
    let mut lines: Vec<String> = vec![o::CHALLENGE_LINE.into()];
    if let Some(pvp) = get(me, "pvp").filter(|p| truthy(Some(p))) {
        lines.push(o::rating_line(&tpl(pvp.get("rating")), &tpl(pvp.get("wins")), &tpl(pvp.get("losses"))));
    }
    let offer = get(hall, "offer").filter(|x| truthy(Some(x)));
    let acts: Vec<Value>;
    if st == "queued" {
        acts = vec![act("unqueue", o::LEAVE_QUEUE, None)];
        let n = tpl(Some(get(hall, "n").unwrap_or(&json!(0))));
        lines.push(if truthy(get(hall, "casual")) {
            o::casual_queued(&n)
        } else {
            o::queued_line(&tpl(Some(get(hall, "band").unwrap_or(&json!(0)))), &n)
        });
    } else if st == "offer" && offer.is_some() {
        let until = get(offer, "until").map_or(0.0, |v| js::number(Some(v)));
        let left = 0f64.max(((until - now) / 1000.0).ceil());
        acts = if left > 0.0 { vec![act("accept", o::ACCEPT, None), act("decline", o::DECLINE, None)] } else { vec![] };
        let vs = billed(get(offer, "vs"));
        let rating = vs.get("rating").filter(|r| !r.is_null()).map_or_else(|| "?".to_string(), |r| tpl(Some(r)));
        lines.push(o::offer_line(&tpl(vs.get("name")), &rating));
        lines.push(o::offer_clock(left as i64));
        if truthy(get(offer, "casual")) {
            lines.push(o::CASUAL_OFFER.into());
        }
    } else if st == "going" {
        acts = vec![];
        let vs = billed(get(get(hall, "go"), "vs"));
        let name = vs.get("name").filter(|n| !n.is_null()).map_or_else(|| w::FIGHTER.to_string(), |n| tpl(Some(n)));
        lines.push(o::going_line(&name));
    } else {
        acts = vec![act("queue", o::FIND_MATCH, why), act("casual", o::CASUAL_MATCH, why)];
        lines.push(o::CASUAL_LINE.into());
    }
    let challenge = json!({
        "key": "challenge", "kind": "challenge", "title": o::CHALLENGE_TITLE,
        "state": o::queue_state(&st),
        "fighters": [], "acts": acts, "lines": lines,
        "offer": if st == "offer" { billed(get(offer, "vs")) } else { Value::Null },
    });
    [players, challenge]
}

fn place_session(cards: &mut Vec<Value>, c: Value) {
    if truthy(c.get("code")) {
        cards.insert(0, c);
    } else {
        cards.push(c);
    }
}
fn queued_of(hall: Option<&Value>) -> bool {
    matches!(get(hall, "queue").and_then(Value::as_str), Some("queued" | "offer"))
}

/// `sessionCard(v, { guest, busy, queued })`: the private session's card.
pub fn session_card(v: Option<&Value>, guest: bool, busy: bool, queued: bool) -> Value {
    if !truthy(get(v, "in")) {
        let wait = if busy {
            Some(o::WHY_BUSY)
        } else if queued {
            Some(o::PRIV_QUEUED)
        } else {
            None
        };
        let mut lines = vec![json!(o::PRIV_LINE)];
        if truthy(get(v, "word")) {
            lines.push(get(v, "word").cloned().unwrap_or(Value::Null));
        }
        let mut acts = vec![act("privHost", o::PRIV_HOST, if guest { Some(o::PRIV_HOST_GUEST) } else { wait })];
        if let Some(back) = get(v, "back").filter(|b| truthy(Some(b))) {
            acts.push(json!({ "act": "privJoin", "label": o::priv_rejoin(&tpl(Some(back))), "why": wait, "data": { "code": back } }));
        }
        return json!({
            "key": "session", "kind": "session", "title": o::PRIV_TITLE, "state": o::priv_state("none"),
            "fighters": [], "lines": lines, "acts": acts,
            "join": { "label": o::PRIV_JOIN, "field": o::PRIV_CODE_LABEL, "hint": o::PRIV_CODE_HINT, "why": wait },
        });
    }
    let code = tpl(get(v, "code"));
    let mut head = json!({
        "key": "session", "kind": "session", "title": o::priv_title_in(&code),
        "state": if truthy(get(v, "host")) { o::priv_state("host") } else { o::priv_state("member") },
        "fighters": [], "code": get(v, "code").cloned().unwrap_or(Value::Null),
    });
    let st = get(v, "state").filter(|s| truthy(Some(s)));
    let Some(wv) = st else {
        let mut lines = vec![json!(o::priv_share(&code))];
        if truthy(get(v, "word")) {
            lines.push(get(v, "word").cloned().unwrap_or(Value::Null));
        }
        return merge(
            head,
            json!({ "lines": lines, "acts": [act("privLeave", o::PRIV_LEAVE, None)], "members": [], "results": [] }),
        );
    };
    let wq = Some(wv);
    let host = get(wq, "h").and_then(Value::as_f64) == Some(1.0);
    let empty = Vec::new();
    let members_raw = get(wq, "m").and_then(Value::as_array).unwrap_or(&empty);
    let id_eq = |a: Option<&Value>, b: Option<&Value>| {
        a.unwrap_or(&Value::Null) == b.unwrap_or(&Value::Null) && a.is_some() == b.is_some()
    };
    let name = |id: Option<&Value>| -> String {
        members_raw
            .iter()
            .find(|x| id_eq(x.get(0), id))
            .and_then(|x| x.get(1))
            .filter(|n| !n.is_null())
            .map_or_else(String::new, |n| tpl(Some(n)))
    };
    let ph = get(wq, "ph").and_then(Value::as_str);
    let on = truthy(get(wq, "o")) && ph != Some("done") && ph != Some("void");
    let decided = on && matches!(ph, Some("end" | "verdict" | "heal"));
    let fv = get(wq, "f").and_then(Value::as_array).unwrap_or(&empty);
    let mut lines = vec![json!(o::priv_share(&code))];
    if on && fv.len() == 2 {
        lines.push(json!(o::priv_on(&name(fv.first()), &name(fv.get(1)))));
    } else {
        lines.push(json!(o::PRIV_WAIT_HOST));
        if truthy(get(wq, "r")) || truthy(get(wq, "b")) {
            lines.push(json!(o::priv_picks(&name(wq.and_then(|x| x.get("r"))), &name(wq.and_then(|x| x.get("b"))))));
        }
    }
    lines.push(json!(o::priv_members(members_raw.len() as i64)));
    let lo = truthy(get(wq, "lo"));
    if lo {
        lines.push(json!(o::PRIV_LOCKED));
    }
    if truthy(get(v, "word")) {
        lines.push(get(v, "word").cloned().unwrap_or(Value::Null));
    }
    let (wme, whm, wr, wb) = (wv.get("me"), wv.get("hm"), wv.get("r"), wv.get("b"));
    let members: Vec<Value> = members_raw
        .iter()
        .map(|x| {
            let id = x.get(0);
            let n = x.get(1).cloned().unwrap_or(Value::Null);
            let guest_of = truthy(x.get(2));
            let here = truthy(x.get(3));
            let banner = x.get(5).filter(|b| truthy(Some(b))).cloned().unwrap_or(Value::Null);
            let mut roles = Vec::new();
            if id_eq(id, wme) {
                roles.push(o::priv_role("you"));
            }
            if id_eq(id, whm) {
                roles.push(o::priv_role("host"));
            }
            if id_eq(id, wr) {
                roles.push(o::priv_role("red"));
            }
            if id_eq(id, wb) {
                roles.push(o::priv_role("blue"));
            }
            if guest_of {
                roles.push(o::priv_role("guest"));
            }
            if !here {
                roles.push(o::priv_role("away"));
            }
            let ids = tpl(id);
            let mut acts = Vec::new();
            if host {
                let no = if on {
                    Some(o::PRIV_BOUT_ON)
                } else if !here {
                    Some(o::PRIV_AWAY_WHY)
                } else if guest_of {
                    Some(o::PRIV_GUEST_WHY)
                } else {
                    None
                };
                acts.push(json!({ "act": "privPick", "label": o::PRIV_MAKE_RED,
                    "why": no.or(id_eq(id, wr).then_some(o::PRIV_IS_RED)), "data": { "r": id }, "key": format!("aw-priv-{ids}-r") }));
                acts.push(json!({ "act": "privPick", "label": o::PRIV_MAKE_BLUE,
                    "why": no.or(id_eq(id, wb).then_some(o::PRIV_IS_BLUE)), "data": { "b": id }, "key": format!("aw-priv-{ids}-b") }));
                if !id_eq(id, whm) {
                    acts.push(json!({ "act": "privKick", "label": o::PRIV_REMOVE, "why": null, "data": { "m": id }, "key": format!("aw-priv-{ids}-kick") }));
                }
            }
            json!({ "id": id, "name": n, "me": id_eq(id, wme), "banner": banner, "red": id_eq(id, wr), "blue": id_eq(id, wb), "roles": roles, "acts": acts })
        })
        .collect();
    if on && fv.iter().any(|f| id_eq(Some(f), wme)) {
        head["state"] = json!(o::priv_state("fighter"));
    }
    let acts = if host {
        vec![
            json!({ "act": "privGo", "label": o::PRIV_START,
                "why": if on { Some(o::PRIV_BOUT_ON) } else if !(truthy(wr) && truthy(wb)) { Some(o::PRIV_NO_PICKS) } else { None }, "key": "aw-priv-go" }),
            json!({ "act": "privVoid", "label": o::PRIV_VOID,
                "why": if !on { Some(o::PRIV_NO_BOUT) } else if decided { Some(o::PRIV_HAS_RESULT) } else { None }, "key": "aw-priv-void" }),
            json!({ "act": "privLock", "label": if lo { o::PRIV_UNLOCK } else { o::PRIV_LOCK }, "why": null,
                "data": { "l": if lo { 0 } else { 1 } }, "key": "aw-priv-lock" }),
            json!({ "act": "privClose", "label": o::PRIV_CLOSE, "why": null, "key": "aw-priv-close" }),
        ]
    } else {
        vec![json!({ "act": "privLeave", "label": o::PRIV_LEAVE, "why": null, "key": "aw-priv-leave" })]
    };
    let results: Vec<String> = get(wq, "hist")
        .and_then(Value::as_array)
        .unwrap_or(&empty)
        .iter()
        .map(|h| {
            let win = h.get(2).and_then(Value::as_f64).and_then(|x| (x == 0.0 || x == 1.0).then_some(x as i64));
            o::priv_result(&tpl(h.get(0)), &tpl(h.get(1)), win, h.get(3).and_then(Value::as_str).unwrap_or(""))
        })
        .collect();
    merge(head, json!({ "lines": lines, "acts": acts, "members": members, "results": results }))
}

/// `teamPageOnline(board)`: the Team page over the service's board.
pub fn team_page_online(board: &Value) -> Value {
    let tm = get(Some(board), "team");
    let me = get(Some(board), "me");
    let st = get(tm, "standings").cloned().unwrap_or(json!({ "red": 0, "blue": 0 }));
    let (red, blue) = (num(st.get("red")), num(st.get("blue")));
    // a count the board leaves out compares as JS's undefined: never more, never less
    let (cr, cb) = (st.get("red").map_or(f64::NAN, |_| red), st.get("blue").map_or(f64::NAN, |_| blue));
    let leader = if cr > cb {
        Some("red")
    } else if cb > cr {
        Some("blue")
    } else {
        None
    };
    let total = cr + cb;
    let row_of = |r: &Value| {
        json!({
            "name": r.get("name"), "home": "", "banner": r.get("banner"),
            "title": get(Some(r), "title").cloned().unwrap_or(Value::Null),
            "wins": get(Some(r), "wins").cloned().unwrap_or(json!(0)), "losses": 0,
            "points": get(Some(r), "points").cloned().unwrap_or(json!(0)), "rank": r.get("rank"), "you": truthy(r.get("you")),
        })
    };
    let laurel = get(tm, "laurel").cloned().unwrap_or(Value::Null);
    let banners: Vec<Value> = BANNERS
        .iter()
        .map(|&b| {
            let r = get(get(tm, "rosters"), b).cloned().unwrap_or(json!({ "rows": [], "pinned": null, "total": 0 }));
            json!({
                "banner": b, "name": t::name(b), "motto": t::motto(b), "lore": t::lore(b),
                "points": get(Some(&st), b).cloned().unwrap_or(json!(0)),
                "laurel": laurel.as_str() == Some(b),
                "fighters": get(get(tm, "members"), b).cloned().unwrap_or(json!(0)),
                "rows": r.get("rows").and_then(Value::as_array).map(|a| a.iter().map(row_of).collect::<Vec<_>>()).unwrap_or_default(),
                "pinned": if truthy(r.get("pinned")) { row_of(&r["pinned"]) } else { Value::Null },
                "total": r.get("total"),
            })
        })
        .collect();
    let mut lines = vec![match leader {
        Some(l) => t::leads(t::name(l)),
        None => t::LEVEL.into(),
    }];
    if truthy(Some(&laurel)) {
        lines.push(t::laurel(t::name(laurel.as_str().unwrap_or(""))));
    }
    let my_banner = get(me, "banner").filter(|b| truthy(Some(b)));
    let points = get(me, "points").map_or(0.0, |p| num(Some(p)));
    match my_banner {
        Some(b) => {
            lines.push(t::under(t::the(b.as_str().unwrap_or("")).unwrap_or("undefined")));
            lines.push(t::given(points as i64));
        }
        None => {
            lines.push(t::NONE.into());
            lines.push(w::JOIN_WHERE.into());
        }
    }
    let season = get(Some(board), "season").cloned().unwrap_or(Value::Null);
    let mb = my_banner.and_then(Value::as_str).unwrap_or("");
    let roster = get(get(tm, "rosters"), mb);
    let mut rows: Vec<Value> = get(roster, "rows").and_then(Value::as_array).cloned().unwrap_or_default();
    if let Some(p) = get(roster, "pinned").filter(|p| truthy(Some(p))) {
        rows.push(p.clone());
    }
    let bouts_for =
        rows.iter().find(|r| truthy(r.get("you"))).and_then(|r| get(Some(r), "wins")).cloned().unwrap_or(json!(0));
    let left = get(me, "left").filter(|l| truthy(Some(l)));
    json!({
        "joined": my_banner.cloned().unwrap_or(Value::Null),
        "season": season,
        "seasonName": o::season_short(num(Some(&season)) as i64),
        "day": get(Some(board), "day"),
        "standings": {
            "red": st.get("red"), "blue": st.get("blue"), "leader": leader,
            "redShare": if total > 0.0 { js::round((red / total) * 1000.0) / 1000.0 } else { 0.5 },
        },
        "laurel": laurel,
        "laurelYou": my_banner.is_some() && Some(&laurel) == my_banner,
        "given": get(me, "points").cloned().unwrap_or(json!(0)),
        "boutsFor": bouts_for,
        "left": left.map(|l| json!({ "banner": l, "season": me.and_then(|m| m.get("leftSeason")) })),
        "banners": banners,
        "lines": lines,
        "online": true,
    })
}

/// `ladderTitleOfReached(n)`: the title a climb of `n` bouts won in order gives, or `None`.
pub fn ladder_title_of_reached(n: f64) -> Option<&'static str> {
    let n = i64::from(super::ladder::to_i32(n)).max(0);
    let tiers = n / (BOUTS_PER_TIER + 1);
    (tiers > 0).then(|| text::TITLES[(TIER_COUNT as i64).min(tiers) as usize - 1])
}

/// `ARENA_SEASON_EPOCH_S`.
pub const ARENA_SEASON_EPOCH_S: f64 = 1_790_553_600.0;
/// `ARENA_SEASON_S`: eight weeks.
pub const ARENA_SEASON_S: f64 = 8.0 * 7.0 * 24.0 * 3600.0;
/// `arenaSeasonOf(nowS)`: the realm's season holding `nowS`.
// shortcut: private copy of src/net/arena/arenaLaw.js:arenaSeasonOf and arenaSeasonDay (owned by module pvp), dedupe at merge.
pub fn arena_season_of(now_s: f64) -> i64 {
    let n = if now_s.is_nan() { 0.0 } else { now_s.floor() };
    1f64.max(((n - ARENA_SEASON_EPOCH_S) / ARENA_SEASON_S).floor() + 1.0) as i64
}
/// `arenaSeasonDay(nowS)`: the season's day, 1..56.
pub fn arena_season_day(now_s: f64) -> i64 {
    let n = if now_s.is_nan() { 0.0 } else { now_s.floor() };
    ((((n - ARENA_SEASON_EPOCH_S) % ARENA_SEASON_S) + ARENA_SEASON_S) % ARENA_SEASON_S / 86400.0).floor() as i64 + 1
}
fn season_of_row(r: &Value, board: &Value) -> i64 {
    match r.get("at").and_then(Value::as_f64) {
        Some(at) if at.is_finite() && at > 0.0 => arena_season_of(at),
        _ => num(board.get("season")) as i64,
    }
}

/// `hallBoardOnline(board, name)`: the realm's Hall of Champions on the Leaderboards page.
pub fn hall_board_online(board: &Value, name: &str) -> Value {
    let grand = truthy(get(get(Some(board), "me"), "grand"));
    let fast = get(Some(board), "fast").filter(|f| truthy(Some(f)));
    let mut fast_rows: Vec<Value> = get(fast, "rows").and_then(Value::as_array).cloned().unwrap_or_default();
    if fast.is_some() {
        fast_rows.push(fast.and_then(|f| f.get("pinned")).cloned().unwrap_or(Value::Null));
    }
    let mine = fast_rows
        .iter()
        .find(|r| truthy(r.get("you")) && r.get("name").and_then(Value::as_str).is_some_and(|n| !n.is_empty()))
        .and_then(|r| r.get("name").and_then(Value::as_str))
        .unwrap_or(name)
        .to_string();
    let rows: Vec<Value> = hall_of(board)
        .iter()
        .map(|h| {
            let n = h.get("name").and_then(Value::as_str).unwrap_or("");
            json!({ "name": n, "season": o::season_short(season_of_row(h, board)), "you": grand && !mine.is_empty() && n == mine })
        })
        .collect();
    let empty = if rows.is_empty() { text::undercroft::HALL_NONE } else { "" };
    json!({ "title": text::undercroft::HALL_TITLE, "sub": o::HALL_THEIRS, "rows": rows, "empty": empty })
}
fn hall_of(board: &Value) -> Vec<Value> {
    board
        .get("hall")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter().filter(|h| h.get("name").and_then(Value::as_str).is_some_and(|n| !n.is_empty())).cloned().collect()
        })
        .unwrap_or_default()
}
/// `hallLinesOnline(board, name)`: the Keeper of the Hall online - my names cut by the account's climb, then the
/// realm's Grand Champions.
pub fn hall_lines_online(board: &Value, name: &str) -> Vec<String> {
    use text::undercroft as u;
    let who = if name.is_empty() { w::YOU } else { name };
    let realm = hall_of(board);
    let ladder = arena_ladder_restore(get(get(Some(board), "me"), "ladder").unwrap_or(&Value::Null));
    let mine = hall_of_champions(&ladder, who, &[]);
    let mut lines: Vec<String> = if realm.is_empty() {
        mine
    } else {
        mine.into_iter().map(|l| if l == u::HALL_NONE { u::HALL_NOT_YOU.into() } else { l }).collect()
    };
    if !realm.is_empty() {
        lines.push(String::new());
        lines.push(o::HALL_THEIRS.into());
        for h in &realm {
            lines.push(o::hall_their_at(h.get("name").and_then(Value::as_str).unwrap_or(""), season_of_row(h, board)));
        }
    }
    lines
}
/// `hallPlaques({ ladder, league, gameMinutes, name, board, max })`: the Hall's plaques, the newest first.
pub fn hall_plaques(
    ladder: &ArenaLadder,
    league: &ArenaLeague,
    gm: f64,
    name: &str,
    board: Option<&Value>,
    max: f64,
    draw: &mut NameDraw,
) -> Vec<Value> {
    let cap = if max.is_nan() { 0 } else { 0f64.max(max) as usize };
    if let Some(board) = board.filter(|b| truthy(Some(b))) {
        return hall_of(board)
            .iter()
            .take(cap)
            .map(|h| json!({ "name": h.get("name"), "banner": null, "season": o::season_short(season_of_row(h, board)) }))
            .collect();
    }
    let l = ladder.restored();
    let g = roll_league(league, gm);
    let mut out: Vec<(f64, Value)> = Vec::new();
    if l.grand {
        let year = g.grand_at.map_or(g.season.unwrap_or(0), |ga| season_of(ga as f64));
        let won = g.bouts.iter().find(|b| b.grand && b.won);
        let banner = match won {
            Some(b) => b.team.clone(),
            None => g.team.clone(),
        };
        out.push((year as f64 + 0.5, json!({ "name": if name.is_empty() { w::YOU } else { name }, "banner": banner, "season": w::season_short(year) })));
    }
    for c in roster_grand_champions(league, gm, draw) {
        out.push((c.season as f64, json!({ "name": format!("{} of {}", c.name, c.home), "banner": c.banner, "season": w::season_short(c.season) })));
    }
    out.sort_by(|a, b| cmpf(b.0, a.0));
    out.into_iter().take(cap).map(|x| x.1).collect()
}

/// `boardsPageOnline(board, name)`: the Leaderboards over the service's board.
pub fn boards_page_online(board: &Value, name: &str) -> Value {
    let row = |r: &Value, cells: Vec<String>| {
        json!({ "rank": r.get("rank"), "name": r.get("name"), "home": "", "banner": get(Some(r), "banner").cloned().unwrap_or(Value::Null),
                "you": truthy(r.get("you")), "cells": cells })
    };
    let map = |b: Option<&Value>, cells: &dyn Fn(&Value) -> Vec<String>| {
        let rows: Vec<Value> = get(b, "rows")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|r| row(r, cells(r))).collect())
            .unwrap_or_default();
        let pinned = get(b, "pinned").filter(|p| truthy(Some(p))).map_or(Value::Null, |p| row(p, cells(p)));
        json!({ "rows": rows, "pinned": pinned, "total": b.and_then(|b| b.get("total")) })
    };
    let full = (TIER_COUNT as i64 * (BOUTS_PER_TIER + 1)) as f64;
    let pve_cells = |r: &Value| {
        let reached = num(r.get("reached"));
        vec![
            ladder_title_of_reached(reached).unwrap_or(w::NO_TITLE).to_string(),
            if reached >= full { w::ALL_TEN.into() } else { o::reached(reached as i64 + 1) },
            format!("{}-{}", tpl(r.get("reached")), tpl(r.get("losses"))),
        ]
    };
    let pvp = map(get(Some(board), "pvp"), &|r| {
        let d = r.get("draws");
        let ds = if truthy(d) { tpl(d) } else { String::new() };
        vec![tpl(r.get("rating")), o::pvp_cells(&tpl(r.get("wins")), &tpl(r.get("losses")), &ds)]
    });
    let pve = map(get(Some(board), "pve"), &pve_cells);
    let fast = map(get(Some(board), "fast"), &|r| {
        vec![
            format!("{} day{}", tpl(r.get("days")), if num(r.get("days")) == 1.0 { "" } else { "s" }),
            o::season_short(season_of_row(r, board)),
        ]
    });
    let tm = get(Some(board), "team");
    let sd = get(tm, "standings");
    let (red, blue) = (num(get(sd, "red")), num(get(sd, "blue")));
    let season = num(board.get("season")) as i64;
    let my_banner = bstr(get(get(Some(board), "me"), "banner"));
    let mut team_rows = vec![json!({
        "rank": 1, "name": o::season_short(season), "banner": null, "you": false,
        "cells": [num_str(red), num_str(blue),
            if red == blue { t::LEVEL.to_string() } else { w::leading(t::short(if red > blue { "red" } else { "blue" })) },
            my_banner.map_or(w::NONE, t::short)],
    })];
    if season > 1 {
        let last = get(tm, "last");
        let winner = bstr(get(last, "winner"));
        team_rows.push(json!({
            "rank": 2, "name": o::season_short(season - 1), "banner": get(last, "winner").cloned().unwrap_or(Value::Null), "you": false,
            "cells": [tpl(Some(get(last, "red").unwrap_or(&json!(0)))), tpl(Some(get(last, "blue").unwrap_or(&json!(0)))),
                winner.map_or_else(|| w::LEVEL_SHORT.to_string(), |x| w::won(t::short(x))), w::NONE],
        }));
    }
    let nonempty = |v: &Value| v["rows"].as_array().is_some_and(|a| !a.is_empty());
    let n_team = team_rows.len();
    let champion = get(Some(board), "champion").filter(|c| truthy(Some(c)));
    json!({
        "pve": merge(json!({ "title": w::boards::PVE, "sub": o::PVE_SUB, "cols": w::cols::PVE, "empty": if nonempty(&pve) { "" } else { w::boards::FAST_NONE } }), pve),
        "fast": merge(json!({ "title": w::boards::FAST, "sub": o::FAST_SUB, "cols": w::cols::FAST, "empty": if nonempty(&fast) { "" } else { w::boards::FAST_NONE } }), fast),
        "pvp": merge(json!({ "title": w::boards::PVP, "sub": o::PVP_SUB, "cols": w::cols::PVP, "empty": if nonempty(&pvp) { "" } else { o::PVP_NONE },
            "champion": champion.map_or_else(|| o::NO_CHAMPION.to_string(), |c| o::champion(&tpl(c.get("name")))) }), pvp),
        "team": { "title": w::boards::TEAM, "sub": o::TEAM_SUB, "heads": [w::SEASON], "cols": w::cols::TEAM, "rows": team_rows, "pinned": null, "total": n_team, "empty": "" },
        "hall": hall_board_online(board, name),
    })
}

fn purse_of(me: Option<&Value>) -> Value {
    let v = get(me, "purses").or_else(|| get(get(me, "record"), "purses"));
    match js::safe_int(v) {
        Some(n) if n >= 0 => json!(n),
        _ => Value::Null,
    }
}
/// `arenaHeaderOnline({ board, name })`: the header over the service's board.
pub fn arena_header_online(board: &Value, name: &str) -> Value {
    let me = get(Some(board), "me");
    let l = arena_ladder_restore(get(me, "ladder").unwrap_or(&Value::Null));
    let title = if truthy(get(me, "champion")) {
        Some(o::CHAMPION_TITLE)
    } else if truthy(get(me, "grand")) {
        Some(text::TITLES[TIER_COUNT - 1])
    } else {
        ladder_title(&l)
    };
    let banner = get(me, "banner").filter(|b| truthy(Some(b)));
    let pvp = get(me, "pvp").filter(|p| truthy(Some(p)));
    let rank = get(me, "rank").filter(|r| truthy(Some(r)));
    json!({
        "name": if name.is_empty() { w::YOU } else { name },
        "title": title,
        "banner": get(me, "banner").cloned().unwrap_or(Value::Null),
        "laurel": banner.is_some() && get(get(Some(board), "team"), "laurel") == banner,
        "season": format!("Season {}, day {} of 56", tpl(board.get("season")), tpl(board.get("day"))),
        "record": w::record_line(l.record.wins, l.record.losses),
        "purses": purse_of(me),
        "owed": 0,
        "rating": pvp.map(|p| o::rating_chip(&tpl(p.get("rating")))),
        "rank": rank.map(|r| o::rank_chip(&tpl(Some(r)))),
        "champion": truthy(get(me, "champion")),
        "online": true,
    })
}

/// `recordsPageOnline(board, { league, gameMinutes })`: the Records page over the board's `me`.
pub fn records_page_online(board: Option<&Value>, league: &ArenaLeague, gm: f64) -> Value {
    let me = get(board, "me");
    let l = arena_ladder_restore(get(me, "ladder").unwrap_or(&Value::Null));
    let n = |v: Option<&Value>| js::safe_int(v).filter(|&x| x >= 0).unwrap_or(0);
    let rec = get(me, "record").filter(|r| r.is_object());
    let pvp = get(me, "pvp");
    let (pve_w, pve_l) = match rec {
        Some(r) => (n(r.get("pveWins")), n(r.get("pveLosses"))),
        None => (l.record.wins, l.record.losses),
    };
    let pvp_w = n(if rec.is_some() { get(rec, "pvpWins") } else { get(pvp, "wins") });
    let pvp_l = n(if rec.is_some() { get(rec, "pvpLosses") } else { get(pvp, "losses") });
    let pvp_d = n(if rec.is_some() { get(rec, "pvpDraws") } else { get(pvp, "draws") });
    let wins = pve_w + pvp_w;
    let decided = wins + pve_l + pvp_l;
    let stat = |k: &str, v: String| json!({ "k": k, "v": v });
    let rating = get(pvp, "rating").and_then(Value::as_f64).filter(|r| r.is_finite());
    let stats = vec![
        stat(o::stat::PVE_WINS, pve_w.to_string()),
        stat(o::stat::PVE_LOSSES, pve_l.to_string()),
        stat(o::stat::PVP_WINS, pvp_w.to_string()),
        stat(o::stat::PVP_LOSSES, pvp_l.to_string()),
        stat(o::stat::PVP_DRAWS, pvp_d.to_string()),
        stat(
            w::stat::SHARE,
            if decided > 0 {
                format!("{}%", num_str(js::round((wins as f64 / decided as f64) * 100.0)))
            } else {
                "-".into()
            },
        ),
        stat(w::stat::BEST, if rec.is_some() { n(get(rec, "best")) } else { l.record.best }.to_string()),
        stat(o::stat::RATING, if truthy(pvp) { rating.map_or_else(|| "-".to_string(), num_str) } else { "-".into() }),
        stat(w::stat::CHAMPIONS, l.champs.iter().filter(|c| **c).count().to_string()),
    ];
    let recent = get(me, "recent").and_then(Value::as_array);
    let int_in = |v: Option<&Value>, hi: i64| js::safe_int(v).filter(|&x| x >= 0 && x <= hi).unwrap_or(0);
    let bouts: Vec<Value> = recent
        .map(|a| a.iter().filter(|b| b.is_object()).take(20).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .map(|b| {
            let pve = b.get("kind").and_then(Value::as_str) != Some("pvp");
            let tier = int_in(b.get("tier"), TIER_COUNT as i64 - 1) as usize;
            let step = int_in(b.get("step"), BOUTS_PER_TIER);
            let champ = step == BOUTS_PER_TIER;
            let draw = b.get("won") == Some(&Value::Null);
            let won = b.get("won") == Some(&Value::Bool(true));
            let rt = b.get("rating");
            let rating = match (get(rt, "after").and_then(Value::as_f64), get(rt, "before").and_then(Value::as_f64)) {
                (Some(a), Some(bf)) if a.is_finite() && bf.is_finite() && truthy(rt) => {
                    o::rating_move(&num_str(a), a - bf)
                }
                _ => String::new(),
            };
            let at = b.get("at").and_then(Value::as_f64).filter(|a| a.is_finite() && *a > 0.0);
            let label = if pve {
                if champ {
                    if tier == TIER_COUNT - 1 {
                        text::GRAND_LABEL.to_string()
                    } else {
                        text::CHAMP_LABEL.to_string()
                    }
                } else {
                    text::bout_label(step + 1)
                }
            } else if b.get("rated") == Some(&Value::Bool(false)) {
                o::UNRATED_SHORT.into()
            } else {
                rating
            };
            let opp_name = get(b.get("opponent"), "name").and_then(Value::as_str).filter(|s| !s.is_empty());
            let opp = match opp_name {
                Some(s) => s.to_string(),
                None if pve => {
                    let tr = &LADDER_TIERS[tier];
                    opponent_line(if champ { tr.champion } else { tr.bouts[step as usize] })
                }
                None => w::FIGHTER.into(),
            };
            let how = match b.get("how").and_then(Value::as_str) {
                Some("draw") => w::how("draw").unwrap_or("").to_string(),
                Some(h) => {
                    w::how(h).or(if h == "forfeit" { Some(o::HOW_FORFEIT) } else { None }).unwrap_or("").to_string()
                }
                None => String::new(),
            };
            json!({
                "when": at.map_or_else(String::new, |a| o::bout_when(arena_season_of(a), arena_season_day(a))),
                "tier": if pve { text::TIERS[tier] } else { o::LIVE_PLAYERS },
                "label": label,
                "opp": opp,
                "result": if draw { w::DREW } else if won { w::WON_WORD } else { w::LOST_WORD },
                "won": won,
                "draw": draw,
                "how": how,
                "purse": 0,
                "points": n(b.get("points")),
                "banner": "",
            })
        })
        .collect();
    let mut titles: Vec<&str> = ladder_titles(&l);
    if truthy(get(me, "champion")) {
        titles.insert(0, o::CHAMPION_TITLE);
    }
    let empty = if recent.is_none() {
        o::NO_RECENT
    } else if bouts.is_empty() {
        o::NO_BOUTS
    } else {
        ""
    };
    json!({
        "stats": stats,
        "bouts": bouts,
        "title": if truthy(get(me, "champion")) { Some(o::CHAMPION_TITLE) } else { ladder_title(&l) },
        "titles": titles,
        "online": o::RECORDS_ONLINE,
        "empty": empty,
        "wagers": book_lines(&roll_league(league, gm).book),
    })
}

/// `pendingBoard(nowS)`: the realm's board before the service's is in - its season and day by the wall clock.
pub fn pending_board(now_s: f64) -> Value {
    let none = json!({ "rows": [], "pinned": null, "total": 0 });
    json!({
        "season": arena_season_of(now_s), "day": arena_season_day(now_s), "me": {},
        "team": { "standings": { "red": 0, "blue": 0 }, "rosters": {}, "members": {}, "laurel": null, "last": null },
        "pve": none, "pvp": none, "fast": none, "hall": [],
    })
}
/// `ladderPageWaiting(line)`: the Ladder page before the account's climb is in.
pub fn ladder_page_waiting(line: &str) -> Value {
    let mut law = ladder_page(&new_arena_ladder());
    if let Some(tiers) = law["tiers"].as_array_mut() {
        for tr in tiers.iter_mut() {
            tr["state"] = json!("waiting");
            if let Some(bs) = tr["bouts"].as_array_mut() {
                for b in bs.iter_mut() {
                    b["next"] = json!(false);
                }
            }
        }
    }
    json!({ "tiers": law["tiers"], "current": null, "grand": false, "titles": [], "next": null, "online": line, "waiting": true })
}
/// `ladderCardWaiting(line)`: the Bouts page's ladder card before the account's climb is in.
pub fn ladder_card_waiting(line: &str) -> Value {
    json!({ "key": "ladder", "kind": "ladder", "title": w::LADDER_BOUT, "state": w::tier_state("waiting"),
            "fighters": [], "acts": [act("fight", w::FIGHT, Some(line))], "lines": [] })
}

/// `arenaBoard(o)`: every page at once - the window's whole model.
pub fn arena_board(i: BoardIn) -> Value {
    let BoardIn {
        ladder,
        league,
        game_minutes: gm,
        name,
        at_gate,
        on_sand,
        health_share,
        gold,
        live_hour,
        begun,
        replays,
        online,
        wall_now_s,
        draw,
    } = i;
    let on = online.as_ref().filter(|x| truthy(x.get("board")));
    let flag = |o: Option<&Value>, k: &str| truthy(get(o, k));
    let Some(on) = on else {
        let mut bouts = bouts_page(&ladder, &league, gm, at_gate, on_sand, health_share, gold, live_hour, begun, draw);
        let onl = online.as_ref().filter(|x| truthy(Some(x)));
        if let Some(onv) = onl {
            if let Some(cards) = bouts["cards"].as_array_mut() {
                for c in cards.iter_mut() {
                    if c["kind"] == "players" {
                        let [p, _] = online_cards(
                            get(Some(onv), "hall"),
                            None,
                            flag(onl, "guest"),
                            flag(onl, "busy"),
                            flag(onl, "inSession"),
                            num(get(onl, "now")),
                        );
                        *c = p;
                    }
                }
            }
            if let Some(session) = get(onl, "session").filter(|s| truthy(Some(s))) {
                let card = session_card(
                    Some(session),
                    flag(onl, "guest"),
                    flag(onl, "busy") && !truthy(session.get("in")),
                    queued_of(get(onl, "hall")),
                );
                if let Some(cards) = bouts["cards"].as_array_mut() {
                    place_session(cards, card);
                }
            }
        }
        let mut m = json!({
            "header": arena_header(&ladder, &league, gm, &name),
            "bouts": bouts,
            "ladder": ladder_page(&ladder),
            "team": team_page(&ladder, &league, gm, &name, draw),
            "boards": boards_page(&ladder, &league, gm, &name, draw),
            "records": records_page(&ladder, &league, gm, &replays, at_gate),
            "rules": rules_page(),
        });
        if let Some(onv) = onl {
            let away = get(Some(onv), "away").and_then(Value::as_str).map(str::to_string);
            let shut_why = get(Some(onv), "shutWhy").cloned();
            let wait_line = away.clone().unwrap_or_else(|| o::CLIMB_WAIT.into());
            m["ladder"] = ladder_page_waiting(&wait_line);
            if let Some(cards) = m["bouts"]["cards"].as_array_mut() {
                for c in cards.iter_mut() {
                    if c["kind"] == "ladder" {
                        *c = ladder_card_waiting(&wait_line);
                    }
                }
                if let Some(sw) = shut_why.filter(|s| truthy(Some(s))) {
                    for c in cards.iter_mut().filter(|c| c["kind"] == "exhibition") {
                        if let Some(acts) = c["acts"].as_array_mut() {
                            for a in acts.iter_mut().filter(|a| a["act"] == "watch") {
                                if a["why"].is_null() {
                                    a["why"] = sw.clone();
                                }
                            }
                        }
                    }
                }
            }
            let mut rec = records_page_online(None, &league, gm);
            rec["stats"] = json!([]);
            if let Some(a) = &away {
                rec["empty"] = json!(a);
            }
            m["records"] = rec;
            let now_s = get(Some(onv), "nowS").and_then(Value::as_f64).filter(|x| x.is_finite()).unwrap_or(wall_now_s);
            let wait = pending_board(now_s);
            let mut header = arena_header_online(&wait, &name);
            header["title"] = Value::Null;
            header["record"] = json!("");
            m["header"] = header;
            let mut team = team_page_online(&wait);
            team["lines"] = json!([away.clone().unwrap_or_else(|| o::ROLL_WAIT.into())]);
            m["team"] = team;
            let mut boards = boards_page_online(&wait, &name);
            for k in ARENA_BOARDS {
                let b = &mut boards[k];
                b["rows"] = json!([]);
                b["pinned"] = Value::Null;
                b["total"] = json!(0);
                b["empty"] = json!(away.clone().unwrap_or_else(|| o::ROLL_WAIT.into()));
            }
            if let Some(p) = boards["pvp"].as_object_mut() {
                p.remove("champion");
            }
            m["boards"] = boards;
        }
        return m;
    };
    let board = &on["board"];
    let oo_ladder = match get(get(Some(board), "me"), "ladder") {
        Some(l) => arena_ladder_restore(l),
        None => ladder.clone(),
    };
    let mut bouts = bouts_page(&oo_ladder, &league, gm, at_gate, on_sand, health_share, gold, live_hour, begun, draw);
    let mut cards = Vec::new();
    for c in bouts["cards"].as_array().cloned().unwrap_or_default() {
        if c["kind"] == "players" {
            cards.extend(online_cards(
                get(Some(on), "hall"),
                get(Some(board), "me"),
                flag(Some(on), "guest"),
                flag(Some(on), "busy"),
                flag(Some(on), "inSession"),
                num(get(Some(on), "now")),
            ));
        } else {
            cards.push(c);
        }
    }
    if let Some(session) = get(Some(on), "session").filter(|s| truthy(Some(s))) {
        place_session(
            &mut cards,
            session_card(
                Some(session),
                flag(Some(on), "guest"),
                flag(Some(on), "busy") && !truthy(session.get("in")),
                queued_of(get(Some(on), "hall")),
            ),
        );
    }
    bouts["cards"] = json!(cards);
    let mut lp = ladder_page(&oo_ladder);
    lp["online"] = json!(o::LADDER_ONLINE);
    let mut rules = rules_page();
    rules.push(json!({ "head": o::RULES_HEAD, "lines": o::RULES_LINES }));
    let hall: Vec<String> = get(Some(board), "hall")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|h| o::hall_their(&tpl(h.get("name")))).collect())
        .unwrap_or_default();
    json!({
        "header": arena_header_online(board, &name),
        "bouts": bouts,
        "ladder": lp,
        "team": team_page_online(board),
        "boards": boards_page_online(board, &name),
        "records": records_page_online(Some(board), &league, gm),
        "rules": rules,
        "hall": hall,
    })
}
