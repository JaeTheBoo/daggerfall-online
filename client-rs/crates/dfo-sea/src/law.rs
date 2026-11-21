//! The sea's boards as the client reads the services' answers (`src/net/sea/seaBountyLaw.js`, `src/net/sea/seaSeasonLaw.js`).
//! The service decides each figure; the client only reads and shows it.

use serde::Serialize;
use serde_json::Value;

use crate::js::{js_len, safe_int};

/// The fewest and most gold one bounty post may put on a head.
pub const SEA_BOUNTY_MIN: i64 = 100;
pub const SEA_BOUNTY_MAX: i64 = 50_000;
/// The posts a freeport's board offers.
pub const SEA_BOUNTY_POSTS: [i64; 3] = [500, 2000, 10_000];
/// A captain is wanted this many days after a kill at sea.
pub const SEA_WANTED_DAYS: i64 = 14;
/// The bounty board's rows at most.
pub const SEA_BOARD_MAX: usize = 12;
/// The season board's rows each way, and the last season's shown.
pub const SEA_SEASON_ROWS: usize = 10;
pub const SEA_SEASON_LAST_ROWS: usize = 3;

/// A post's gold, well-formed (`seaBountyGoldOk`).
pub fn sea_bounty_gold_ok(n: &Value) -> bool {
    safe_int(Some(n)).is_some_and(|n| (SEA_BOUNTY_MIN..=SEA_BOUNTY_MAX).contains(&n))
}

/// A post's request id (`SEA_BOUNTY_RID_RE`: 8 to 40 of `A-Za-z0-9_-`).
pub fn sea_bounty_rid_ok(s: &str) -> bool {
    (8..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn whole(v: Option<&Value>) -> i64 {
    safe_int(v).filter(|&n| n >= 0).unwrap_or(0)
}
fn name_ok(v: Option<&Value>) -> Option<String> {
    let s = v?.as_str()?;
    (js_len(s) > 0 && js_len(s) <= 64).then(|| s.to_string())
}

/// A wanted captain on the bounty board.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Wanted {
    pub char: String,
    pub name: String,
    pub kills: i64,
    pub bounty: i64,
}

/// The bounty board's answer (`readSeaBoard`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeaBoard {
    pub wanted: Vec<Wanted>,
    pub owed: i64,
    pub refund: i64,
    pub mine: i64,
    pub prizes: i64,
    pub back: i64,
}

/// The bounty board as the client reads it: malformed rows dropped, `None` for a body that is no board.
pub fn read_sea_board(v: &Value) -> Option<SeaBoard> {
    let rows = v.as_object()?.get("wanted")?.as_array()?;
    let wanted = rows
        .iter()
        .take(SEA_BOARD_MAX)
        .filter_map(|w| {
            let w = w.as_object()?;
            let ch = w.get("char")?.as_str()?;
            if js_len(ch) > 40 {
                return None;
            }
            Some(Wanted {
                char: ch.to_string(),
                name: name_ok(w.get("name"))?,
                kills: whole(w.get("kills")),
                bounty: whole(w.get("bounty")),
            })
        })
        .collect();
    let g = |k: &str| whole(v.get(k));
    Some(SeaBoard {
        wanted,
        owed: g("owed"),
        refund: g("refund"),
        mine: g("mine"),
        prizes: g("prizes"),
        back: g("back"),
    })
}

/// A row of the season board.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeasonRow {
    pub name: String,
    pub n: i64,
}

/// The asking character's place on one board.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rank {
    pub rank: i64,
    pub n: i64,
}

/// One way of the board (the deepest voyages, or the legends ended).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ways<T> {
    pub deep: T,
    pub legends: T,
}

/// The season board's answer (`readSeaSeasonBoard`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeasonBoard {
    pub season: i64,
    pub ends: i64,
    pub deep: Vec<SeasonRow>,
    pub legends: Vec<SeasonRow>,
    pub mine: Ways<Option<Rank>>,
    pub last: Ways<Vec<SeasonRow>>,
}

fn season_rows(list: Option<&Value>, max: usize) -> Vec<SeasonRow> {
    let Some(list) = list.and_then(Value::as_array) else { return vec![] };
    list.iter()
        .take(max)
        .filter_map(|r| {
            let r = r.as_object()?;
            Some(SeasonRow { name: name_ok(r.get("name"))?, n: whole(r.get("n")) })
        })
        .collect()
}

fn rank_of(m: Option<&Value>) -> Option<Rank> {
    let m = m?.as_object()?;
    let rank = safe_int(m.get("rank")).filter(|&r| r >= 1)?;
    Some(Rank { rank, n: whole(m.get("n")) })
}

/// The season board as the client reads it: malformed rows dropped, `None` for a body that is no board.
pub fn read_sea_season_board(v: &Value) -> Option<SeasonBoard> {
    let o = v.as_object()?;
    let season = safe_int(o.get("season")).filter(|&s| s >= 1)?;
    let mine = o.get("mine");
    let last = o.get("last");
    Some(SeasonBoard {
        season,
        ends: whole(o.get("ends")),
        deep: season_rows(o.get("deep"), SEA_SEASON_ROWS),
        legends: season_rows(o.get("legends"), SEA_SEASON_ROWS),
        mine: Ways {
            deep: rank_of(mine.and_then(|m| m.get("deep"))),
            legends: rank_of(mine.and_then(|m| m.get("legends"))),
        },
        last: Ways {
            deep: season_rows(last.and_then(|m| m.get("deep")), SEA_SEASON_LAST_ROWS),
            legends: season_rows(last.and_then(|m| m.get("legends")), SEA_SEASON_LAST_ROWS),
        },
    })
}
