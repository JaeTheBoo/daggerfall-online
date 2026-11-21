//! The event board's host (src/ui/eventBoard.js `drawEventBoard`, the frame half): the source read at most every
//! `EVENT_READ_MS`, the board's rows cut from it (`dfo_events::board::model`), its news announced and fed the events'
//! lines (`dfo_events::board::toasts`), and what the plate shows built for dfo-ui-hud's `event_board`. With the board
//! switched off the lines go where they went before (the HUD's line), and the board forgets everything.
//!
//! Departure: where not even the news fits its room the JS says it on the HUD's line instead; here the plate stands
//! down and the news waits (a desktop window always has the room).

use dfo_events::board::kinds::{event_kind_order, event_kind_pref, event_kind_text, is_single};
use dfo_events::board::model::{event_board_model, BoardModel, BoardOptions, BoardRow, EVENT_BOARD_ROWS};
use dfo_events::board::notices::{event_board_on, event_kind_shown, EVENT_BOARD_PREF};
use dfo_events::board::timers::{timer_text, TimerHost};
use dfo_events::board::toasts::{event_announcements, Card, EventToasts};
use dfo_events::board::way::board_text;
use dfo_ui_hud::event_board::{event_rows_for, BoardView, NewsView, RowView, EVENT_READ_MS, EVENT_TALL_ROWS};
use serde_json::Value;

use super::feed::WindowRows;
use super::{WinFrame, WinOut};

pub const UNPORTED: &[(&str, &str)] = &[];

/// The source's doors the board reads (timer_doors.rs carries them): the gate's kills by day (`gate.falls`, else the
/// day's own `gate.fellAt`, gateLink.js `fellAt`), the Elite boards' door (`doors.board`) and the ketch station
/// stood in (`ketchHere`). shortcut: the serpent's kill answers none (no serpent omen runs online) and the
/// province names their fallback; upgrade when the online feed carries them.
struct Doors<'a>(&'a Value);

impl TimerHost for Doors<'_> {
    fn gate_fell_at(&self, day: f64) -> Option<f64> {
        if let Some(at) = super::timer_doors::SourceDoors(self.0).gate_fell_at(day) {
            return Some(at);
        }
        let f = self.0.pointer("/gate/fellAt")?;
        (f.get("day").and_then(Value::as_f64) == Some(day)).then(|| f.get("at").and_then(Value::as_f64)).flatten()
    }
    fn serpent_fell_at(&self, _day: f64) -> Option<f64> {
        None
    }
    fn board_door(&self) -> bool {
        super::timer_doors::SourceDoors(self.0).board_door()
    }
    fn ketch_station_here(&self, _x: f64, _y: f64) -> Option<f64> {
        super::timer_doors::SourceDoors(self.0).ketch_here()
    }
    fn province_name(&self, _lane: f64, fallback: Option<&str>) -> String {
        fallback.unwrap_or_default().to_string()
    }
}

/// The player's switches this frame, off the prefs shelf.
pub struct BoardPrefs {
    /// `eventBoardOn`.
    pub on: bool,
    /// The kinds turned off (`eventKindShown` false), in the kinds' order.
    pub hidden: Vec<&'static str>,
}

impl BoardPrefs {
    /// The switches as `get(key)` reads them (a stored "false" is off; anything else on). `enhanced` and `piece_off`:
    /// under Enhanced Plus the board's HUD piece put away takes it down.
    pub fn read(get: &dyn Fn(&str) -> Option<String>, enhanced: bool, piece_off: bool) -> BoardPrefs {
        let flag = |k: &str| get(k).map(|v| v != "false");
        BoardPrefs {
            on: event_board_on(flag(&format!("pref:{EVENT_BOARD_PREF}")), enhanced, piece_off),
            hidden: event_kind_order()
                .into_iter()
                .filter(|k| !event_kind_shown(flag(&format!("pref:{}", event_kind_pref(k)))))
                .collect(),
        }
    }
}

/// What the plate may show: its news, its rows (the news's own rows left out) and how many more stand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board {
    pub news: Vec<NewsView>,
    pub rows: Vec<RowView>,
    /// The events the plate shows nowhere beyond its rows.
    pub hidden: usize,
}

impl Board {
    /// The plate with its rows cut to `cap` (`eventRowsFor`, then a row fewer until it fits its room); a row cut is
    /// counted among the more.
    pub fn view(&self, cap: usize) -> BoardView {
        let n = self.rows.len().min(cap);
        let more = self.hidden + self.rows.len() - n;
        BoardView {
            title: board_text::title().into(),
            news: self.news.clone(),
            rows: self.rows[..n].to_vec(),
            more: if more > 0 { board_text::more(more as f64) } else { String::new() },
        }
    }

    /// The plate for a screen `h` tall in its room: the most rows that fit, `fits` the plate's measure. None where not
    /// even its news fits, or where nothing is left on it.
    pub fn fitted(&self, h: f64, fits: &dyn Fn(&BoardView) -> bool) -> Option<BoardView> {
        let cap = event_rows_for(h, EVENT_BOARD_ROWS).min(self.rows.len());
        (0..=cap).rev().map(|c| self.view(c)).find(|v| fits(v)).filter(|v| !v.news.is_empty() || !v.rows.is_empty())
    }
}

/// A row's or a news's clock: to its end while live, to its start while coming (`clockOf`).
fn clock_of(r: &BoardRow, now: f64) -> String {
    let t = timer_text(r.at - now);
    if r.live {
        board_text::left(&t)
    } else {
        board_text::starts(&t)
    }
}

/// How far and which way, then where (`whereOf`).
fn where_of(r: &BoardRow) -> String {
    [r.way.as_ref().map(|w| w.text.clone()), r.where_.clone()]
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

/// `newsRowOf`: a news's row: its own event's; a single kind's line with no id, that kind's one row; else none.
pub fn news_row_of<'a>(c: &Card, rows: &'a [BoardRow]) -> Option<&'a BoardRow> {
    if let Some(id) = &c.id {
        return rows.iter().find(|r| r.id == *id);
    }
    if !is_single(&c.kind) {
        return None;
    }
    let mut of_kind = rows.iter().filter(|r| r.kind == c.kind);
    match (of_kind.next(), of_kind.next()) {
        (Some(r), None) => Some(r),
        _ => None,
    }
}

/// `newsWords`: the heading with its phase, and the one line said on the HUD where the plate has no room.
fn news_words(c: &Card, r: Option<&BoardRow>, now: f64) -> (String, String) {
    let heading = event_kind_text(&c.kind).unwrap_or_default();
    let phase = match c.phase.as_deref() {
        None | Some("") => "",
        Some("soon") if !r.is_some_and(|r| r.live) => board_text::soon(),
        Some(_) => board_text::begun(),
    };
    let kind = if phase.is_empty() { heading.to_string() } else { format!("{heading} \u{b7} {phase}") };
    let line = r.map_or(String::new(), |r| {
        let what = [r.title.clone(), where_of(r)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        board_text::alone(heading, &what, &clock_of(r, now))
    });
    (kind, line)
}

fn row_view(r: &BoardRow, now: f64, detail: bool) -> RowView {
    RowView {
        kind: r.kind.clone(),
        title: r.title.clone(),
        clock: clock_of(r, now),
        live: r.live,
        where_: where_of(r),
        detail: if detail { r.detail.clone().unwrap_or_default() } else { String::new() },
    }
}

#[derive(Default)]
pub struct EventBoardHost {
    toasts: EventToasts,
    seen: Vec<(String, bool)>,
    watch_from: Option<f64>,
    read_at: Option<f64>,
    last_ms: Option<f64>,
    model: Option<BoardModel>,
    offset_ms: f64,
    last_hidden: String,
    /// What the plate may show this frame, None while it stands down (off, hidden, or nothing on it).
    pub board: Option<Board>,
}

impl EventBoardHost {
    fn reset(&mut self) {
        *self = EventBoardHost::default();
    }

    /// One frame (`drawEventBoard` less the page): `prefs` the player's switches, `f.covered` the HUD's hide gate.
    pub fn frame(&mut self, f: &WinFrame, rows: &dyn WindowRows, prefs: &BoardPrefs) -> WinOut {
        let mut out = WinOut::default();
        let lines = rows.event_lines();
        let dt = self.last_ms.map_or(0.0, |t| (f.now_ms - t).max(0.0));
        self.last_ms = Some(f.now_ms);
        if !prefs.on {
            // off: a line taken this frame is said where it went before the board
            out.says.extend(lines.into_iter().map(|l| l.text));
            if self.model.is_some() || !self.seen.is_empty() || self.watch_from.is_some() {
                self.reset();
            }
            self.last_ms = Some(f.now_ms);
            return out;
        }
        for k in &prefs.hidden {
            self.toasts.drop_kind(k);
        }
        let hidden_key = prefs.hidden.join(",");
        if hidden_key != self.last_hidden {
            self.last_hidden = hidden_key;
            self.read_at = None;
        }
        let shown = |k: &str| !prefs.hidden.contains(&k);
        if self.read_at.is_none_or(|t| f.now_ms - t >= EVENT_READ_MS) {
            self.read_at = Some(f.now_ms);
            let src = rows.event_source();
            let opts = BoardOptions { max: EVENT_TALL_ROWS, ..BoardOptions::default() };
            let src_v = src.as_ref().unwrap_or(&Value::Null);
            let model = event_board_model(src_v, &Doors(src_v), opts, &shown);
            self.offset_ms = if model.now.is_finite() { model.now - f.now_ms } else { 0.0 };
            if src.is_some() && self.watch_from.is_none() && model.now.is_finite() {
                self.watch_from = Some(model.now);
            }
            if src.is_some() {
                let every: Vec<_> = model.every.iter().map(BoardRow::announce_row).collect();
                for a in event_announcements(&every, &mut self.seen, self.watch_from, &shown) {
                    self.toasts.announce(&a.id, &a.kind, a.phase);
                }
            }
            self.model = Some(model);
        }
        for l in lines.into_iter().filter(|l| shown(&l.kind)) {
            self.toasts.note(&l.kind, &l.text, l.at, l.id.as_deref());
        }
        self.board = None;
        if f.covered {
            // hidden: the news keeps its place and its time
            return out;
        }
        self.toasts.step(dt);
        let now = f.now_ms + self.offset_ms;
        let empty = Vec::new();
        let (all, model_rows) = self.model.as_ref().map_or((&empty, &empty), |m| (&m.all, &m.rows));
        let mut in_news: Vec<&str> = Vec::new();
        let mut news = Vec::new();
        for c in self.toasts.cards() {
            let r = news_row_of(c, all);
            if let Some(r) = r {
                in_news.push(&r.id);
            }
            news.push(NewsView {
                kind: c.kind.clone(),
                heading: news_words(c, r, now).0,
                row: r.map(|r| row_view(r, now, true)),
                notes: c.notes.clone(),
            });
        }
        let shown_rows: Vec<RowView> = model_rows
            .iter()
            .filter(|r| !in_news.contains(&r.id.as_str()))
            .map(|r| row_view(r, now, r.kind == "raid" && r.live))
            .collect();
        if news.is_empty() && shown_rows.is_empty() {
            return out;
        }
        let hidden = all.iter().filter(|r| !in_news.contains(&r.id.as_str())).count().saturating_sub(shown_rows.len());
        self.board = Some(Board { news, rows: shown_rows, hidden });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_events::board::notices::Notice;
    use dfo_intent::WorldView;

    struct Fed(Value, Vec<Notice>);
    impl WindowRows for Fed {
        fn event_source(&self) -> Option<Value> {
            Some(self.0.clone())
        }
        fn event_lines(&self) -> Vec<Notice> {
            self.1.clone()
        }
    }

    fn frame(view: &WorldView, now_ms: f64) -> WinFrame<'_> {
        WinFrame { now_ms, wall_ms: now_ms, view, player: None, covered: false }
    }

    fn on() -> BoardPrefs {
        BoardPrefs { on: true, hidden: Vec::new() }
    }

    #[test]
    fn a_line_makes_news_and_off_says_it_elsewhere() {
        let view = WorldView::default();
        let line = Notice { kind: "gate".into(), text: "The sky darkens.".into(), at: 0.0, id: None };
        let rows = Fed(serde_json::json!({ "now": 1000.0 }), vec![line]);
        let mut h = EventBoardHost::default();
        h.frame(&frame(&view, 0.0), &rows, &on());
        let b = h.board.clone().expect("the news stands");
        assert_eq!(b.news.len(), 1);
        assert_eq!(b.news[0].heading, "Dagon's Breach");
        assert_eq!(b.news[0].notes, vec!["The sky darkens.".to_string()]);
        // off: the line goes to the HUD's line and the board stands down
        let out = h.frame(&frame(&view, 16.0), &rows, &BoardPrefs { on: false, hidden: Vec::new() });
        assert_eq!(out.says, vec!["The sky darkens.".to_string()]);
        assert!(h.board.is_none());
    }

    #[test]
    fn a_hidden_kind_lets_its_line_go() {
        let view = WorldView::default();
        let line = Notice { kind: "star".into(), text: "A star falls.".into(), at: 0.0, id: None };
        let mut h = EventBoardHost::default();
        h.frame(&frame(&view, 0.0), &Fed(Value::Null, vec![line]), &BoardPrefs { on: true, hidden: vec!["star"] });
        assert!(h.board.is_none());
    }

    #[test]
    fn the_board_cuts_rows_to_fit_and_counts_them_more() {
        let row = |t: &str| RowView { title: t.into(), ..RowView::default() };
        let b = Board { news: Vec::new(), rows: vec![row("a"), row("b"), row("c")], hidden: 1 };
        let v = b.fitted(720.0, &|v| v.rows.len() <= 1).unwrap();
        assert_eq!(v.rows.len(), 1);
        assert_eq!(v.more, "3 more in Timers");
        assert!(b.fitted(720.0, &|_| false).is_none());
    }

    #[test]
    fn the_gate_s_kill_is_read_off_the_source() {
        let src = serde_json::json!({ "gate": { "fellAt": { "day": 40.0, "at": 12.0 } } });
        assert_eq!(Doors(&src).gate_fell_at(40.0), Some(12.0));
        assert_eq!(Doors(&src).gate_fell_at(41.0), None);
        assert_eq!(Doors(&Value::Null).gate_fell_at(40.0), None);
    }

    #[test]
    fn prefs_read_the_shelf() {
        let get = |k: &str| (k == "pref:eventBoard-raid").then(|| "false".to_string());
        let p = BoardPrefs::read(&get, false, false);
        assert!(p.on);
        assert_eq!(p.hidden, vec!["raid"]);
        assert!(!BoardPrefs::read(&|_| Some("false".into()), false, false).on);
    }
}
