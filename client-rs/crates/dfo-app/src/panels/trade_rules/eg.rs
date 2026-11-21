//! The Elite Breach's windows from the service's answers: the start window's rows (src/ui/eliteGates/egStartWindow.js
//! egStartRows) and the boards' view (src/ui/eliteGates/egBoardWindow.js egBoardView).

use dfo_events::elite::law::{eg_band_of_hall, eg_start_hall, EG_BANDS, EG_BAND_NAMES, EG_DECREES};
use dfo_events::elite::pay::eg_may_start;
use dfo_ui_world::elitegates::{text, BoardRow, BoardView, Decree, StartModel, StartTile, EG_WAGER_FAMILIES};
use serde_json::Value;

fn ints(v: Option<&Value>) -> Option<Vec<f64>> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_f64).collect())
}

/// egStartWindow.js egStartName: Hall 1, or a Redoubt and its band.
pub fn eg_start_name(ew: i64) -> String {
    if ew <= 0 {
        return text::START_HALL.into();
    }
    let band = EG_BANDS[eg_band_of_hall(eg_start_hall(ew as f64))].name;
    let band = band.strip_prefix("The ").map_or(band.to_string(), |b| format!("the {b}"));
    text::start_redoubt(ew, &band)
}

/// egStartWindow.js egStartRows as the window's model: the preflight's keys, my starts (deepest first in the service's
/// order, Hall 1 last), each member's mark, the Wager held and the Rehearsal. `data` is `/v1/eg/starts`' answer (None:
/// not yet heard, no keys); `members` are (sub, name), me first.
pub fn eg_start_model(
    data: Option<&Value>,
    me: &str,
    members: &[(String, String)],
    wager: &[i64],
    board: bool,
) -> StartModel {
    let keys = data.and_then(|d| d.get("keys")).and_then(Value::as_i64).unwrap_or(0);
    let starts = data.and_then(|d| d.get("starts"));
    let party: Vec<(String, String)> =
        if members.is_empty() { vec![(me.to_string(), String::new())] } else { members.to_vec() };
    let mut tiles = Vec::new();
    if keys > 0 {
        let mut mine = ints(starts.and_then(|s| s.get(me))).unwrap_or_else(|| vec![0.0]);
        if !mine.contains(&0.0) {
            mine.push(0.0);
        }
        for ew in mine {
            let can: Vec<bool> = party
                .iter()
                .map(|(sub, _)| {
                    let s = ints(starts.and_then(|s| s.get(sub)));
                    s.is_some() && eg_may_start(s.as_deref(), ew)
                })
                .collect();
            let name_of = |n: &str| if n.is_empty() { "a companion".to_string() } else { n.to_string() };
            let ewi = ew as i64;
            tiles.push(StartTile {
                ew: ewi,
                name: eg_start_name(ewi),
                band: if ewi > 0 {
                    EG_BAND_NAMES[eg_band_of_hall(eg_start_hall(ew))].to_string()
                } else {
                    String::new()
                },
                marks: if party.len() > 1 {
                    party.iter().zip(&can).map(|((_, n), c)| (name_of(n), *c)).collect()
                } else {
                    Vec::new()
                },
                missing: party.iter().zip(&can).filter(|(_, c)| !**c).map(|((_, n), _)| name_of(n)).collect(),
            });
        }
    }
    // egStartWindow.js egWagerRows: every decree by family, a mark on the held
    let families = EG_WAGER_FAMILIES
        .iter()
        .map(|(k, words)| {
            let ds = EG_DECREES
                .iter()
                .filter(|d| d.fam == *k)
                .map(|d| Decree {
                    id: d.id as i64,
                    name: d.name.into(),
                    line: d.line.into(),
                    held: wager.contains(&(d.id as i64)),
                })
                .collect();
            (k.to_string(), words.to_string(), ds)
        })
        .collect();
    StartModel {
        keys,
        quest_due: false,
        rehearsal: data
            .and_then(|d| d.get("rehearsal"))
            .is_some_and(|r| r.as_bool().unwrap_or(r.as_i64().unwrap_or(0) != 0)),
        board,
        starts: tiles,
        wager: wager.to_vec(),
        families,
    }
}

/// egBoardWindow.js EG_BOARD_TEXT's words.
mod words {
    pub const READING: &str = "Reading the boards...";
    pub const NO_DESCENT: &str = "No company has gone down this season.";
    pub const NO_DEPTHS: &str = "No hall has been cleared this season.";
    pub const NO_DEEPEST: &str = "No Redoubt has been taken yet.";
    pub const NO_BEST: &str = "Your best: no descent yet this season.";
    pub const WAGERED: &str = "wagered";
}

/// egBoardWindow.js egBoardClock: `h:mm:ss`, `m:ss` under the hour.
pub fn eg_board_clock(secs: f64) -> String {
    let s = if secs.is_finite() { secs.max(0.0).floor() as i64 } else { 0 };
    let (h, m, x) = (s / 3600, (s % 3600) / 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{x:02}")
    } else {
        format!("{m}:{x:02}")
    }
}

// egBoardWindow.js dayOf: a UTC day from epoch seconds
fn day_of(at: Option<f64>) -> String {
    match at {
        Some(a) if a.is_finite() && a > 0.0 => {
            let days = (a / 86400.0).floor() as i64;
            // civil from days (Howard Hinnant's algorithm)
            let z = days + 719_468;
            let era = z.div_euclid(146_097);
            let doe = z - era * 146_097;
            let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let d = doy - (153 * mp + 2) / 5 + 1;
            let m = if mp < 10 { mp + 3 } else { mp - 9 };
            let y = yoe + era * 400 + i64::from(m <= 2);
            format!("{y:04}-{m:02}-{d:02}")
        }
        _ => "?".into(),
    }
}

/// egBoardWindow.js EG_BOARD_TABS.
pub const EG_BOARD_TABS: [&str; 6] = ["alone", "few", "company", "depths", "deepest", "runs"];

/// egBoardWindow.js egBoardView: one tab of the service's boards (`board` None while read; `{ error }` a refusal).
/// // shortcut: the `runs` tab (this device's kept recaps, egHud.js egRecapsKept) reads as none kept; upgrade when the
/// recaps are kept on the device.
pub fn eg_board_view(board: Option<&Value>, tab: &str) -> BoardView {
    let empty = |note: String| BoardView { note, ..BoardView::default() };
    if tab == "runs" {
        return empty("No run is kept on this device yet.".into());
    }
    let Some(board) = board else { return empty(words::READING.into()) };
    if let Some(e) = board.get("error").and_then(Value::as_str) {
        return empty(format!("The boards cannot be read now ({e})."));
    }
    let k = if EG_BOARD_TABS.contains(&tab) { tab } else { EG_BOARD_TABS[0] };
    let s = |r: &Value, f: &str| r.get(f).and_then(Value::as_str).unwrap_or("?").to_string();
    let n = |r: &Value, f: &str| r.get(f).and_then(Value::as_f64).unwrap_or(0.0);
    let (b, none): (Option<&Value>, &str) = match k {
        "depths" => (board.get("depths"), words::NO_DEPTHS),
        "deepest" => (board.get("deepest"), words::NO_DEEPEST),
        _ => (board.get("descent").and_then(|d| d.get(k)), words::NO_DESCENT),
    };
    let row = |r: &Value| -> BoardRow {
        let (who, sub, val, flame) = match k {
            "depths" => {
                let names: Vec<&str> = ints(r.get("wg"))
                    .unwrap_or_default()
                    .iter()
                    .filter_map(|id| EG_DECREES.get(*id as usize).map(|d| d.name))
                    .collect();
                let wager = if !names.is_empty() {
                    text::wager(&names.join(", "))
                } else if r.get("wagered").is_some_and(|w| w.as_bool() == Some(true)) {
                    words::WAGERED.into()
                } else {
                    String::new()
                };
                let ew = n(r, "ew");
                let from = if ew > 0.0 { format!("From Redoubt {ew}") } else { String::new() };
                let sub = [from, wager].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" - ");
                (s(r, "name"), sub, format!("Hall {}", n(r, "h")), false)
            }
            "deepest" => {
                (s(r, "name"), day_of(r.get("at").and_then(Value::as_f64)), format!("Redoubt {}", n(r, "w")), false)
            }
            _ => {
                let names: Vec<String> = r
                    .get("names")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect())
                    .filter(|v: &Vec<String>| !v.is_empty())
                    .unwrap_or_else(|| vec!["?".into()]);
                let h = n(r, "h");
                let mut sub = format!("Hall {h} - {}", EG_BAND_NAMES[eg_band_of_hall(h)]);
                if let Some(pr) = r.get("pr").and_then(Value::as_str).filter(|p| !p.is_empty()) {
                    sub = format!("{sub} - {pr}");
                }
                (
                    names.join(", "),
                    sub,
                    eg_board_clock(n(r, "t")),
                    r.get("flame").is_some_and(|f| f.as_bool() == Some(true) || f.as_i64().unwrap_or(0) != 0),
                )
            }
        };
        BoardRow {
            rank: format!("{}.", r.get("rank").map_or("?".to_string(), |v| v.to_string())),
            who,
            sub,
            val,
            you: r.get("you").is_some_and(|y| y.as_bool() == Some(true)),
            flame,
        }
    };
    let rows: Vec<BoardRow> = b
        .and_then(|b| b.get("rows"))
        .and_then(Value::as_array)
        .map(|a| a.iter().map(row).collect())
        .unwrap_or_default();
    let season = board.get("season");
    let sn = |f: &str| season.and_then(|x| x.get(f)).map_or("?".to_string(), |v| v.to_string());
    let mut foot = Vec::new();
    if let Some(p) = board.get("proclamation").filter(|p| p.is_object()) {
        let line = p.get("line").and_then(Value::as_str).filter(|l| !l.is_empty());
        foot.push(format!(
            "This week's Proclamation: {}{}",
            s(p, "name"),
            line.map_or(String::new(), |l| format!(" - {l}"))
        ));
    }
    foot.push(match board.get("best").filter(|b| b.is_object()) {
        Some(b) => format!("Your best: Hall {} - {}", n(b, "h"), eg_board_clock(n(b, "t"))),
        None => words::NO_BEST.into(),
    });
    BoardView {
        season: format!("Season {}, day {}.", sn("n"), sn("day")),
        note: if rows.is_empty() { none.into() } else { String::new() },
        rows,
        pinned: b.and_then(|b| b.get("pinned")).filter(|p| p.is_object()).map(row),
        foot,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_preflight_makes_the_start_rows() {
        let d = json!({"keys": 2, "starts": {"me": [3], "b": [0]}, "rehearsal": true});
        let m = eg_start_model(Some(&d), "me", &[("me".into(), "".into()), ("b".into(), "Bo".into())], &[], true);
        assert_eq!(m.keys, 2);
        assert_eq!(m.starts.iter().map(|t| t.ew).collect::<Vec<_>>(), vec![3, 0]);
        assert_eq!(m.starts[0].missing, vec!["Bo".to_string()]);
        assert!(m.starts[1].missing.is_empty() && m.rehearsal);
        assert!(eg_start_model(None, "me", &[], &[], false).starts.is_empty());
    }

    #[test]
    fn the_boards_view_reads_a_tab() {
        assert_eq!(eg_board_view(None, "alone").note, words::READING);
        let b = json!({"season": {"n": 2, "day": 5}, "descent": {"alone": {"rows": [
            {"rank": 1, "names": ["A"], "h": 12, "t": 3725, "flame": true, "you": true}]}},
            "best": {"h": 12, "t": 61}});
        let v = eg_board_view(Some(&b), "alone");
        assert_eq!(v.season, "Season 2, day 5.");
        assert_eq!((v.rows[0].rank.as_str(), v.rows[0].val.as_str(), v.rows[0].flame), ("1.", "1:02:05", true));
        assert_eq!(v.foot, vec!["Your best: Hall 12 - 1:01".to_string()]);
        assert_eq!(eg_board_view(Some(&b), "deepest").note, words::NO_DEEPEST);
        assert_eq!(day_of(Some(86400.0 * 365.0)), "1971-01-01");
    }
}
