//! The quest faces on the HUD: the tracker card of the tracked quest (`src/ui/quest/questTracker.js`), the herald's
//! news notices (`src/ui/quest/questHerald.js`) and the level and skill notices (`src/ui/levelUp/levelNotice.js`),
//! drawn as classic text bands in place of the enhanced skin's DOM cards. The journal itself is
//! [`journal`](crate::journal).
//!
//! What a card or a notice says is the quest lens's and the level rules' (the caller hands a [`TrackerFrame`] and
//! pushes notices); this file keeps only the notices' clocks and draws. Departures: no fade (the classic art law cuts
//! a glyph under half alpha, so a fading text would blink out), and the live region's speech is the caller's.

use crate::native::{draw_rect, native_metrics, Metrics, DEFAULT_TEXT_COLOR};
use crate::page::{fit, BAD_COLOR, DIM_COLOR, TITLE_COLOR};
use crate::text::{shadow_text, wrap_text, Font, Label};
use crate::Quads;

/// `HERALD_SECONDS` / `HERALD_MAX`, and the level notices' `ANNOUNCE_MS` / `MAX_ROWS`.
pub const HERALD_SECONDS: f64 = 7.0;
pub const HERALD_MAX: usize = 3;
pub const NOTICE_SECONDS: f64 = 4.5;
pub const NOTICE_MAX: usize = 4;
/// `QUEST_URGENT_SECONDS`: under a game day a clock is urgent.
pub const QUEST_URGENT_SECONDS: f64 = 86400.0;
/// `TRACKER_OPENING_MAX`.
pub const TRACKER_OPENING_MAX: usize = 64;

fn plural(n: i64, one: &str, other: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { other })
}

/// `remainWords`: game seconds as days and hours, hours and minutes, or minutes (at least 1).
pub fn remain_words(s: f64) -> String {
    let d = (s / 86400.0).floor() as i64;
    let h = ((s % 86400.0) / 3600.0).floor() as i64;
    let m = ((s % 3600.0) / 60.0).floor() as i64;
    if d > 0 {
        let days = plural(d, "day", "days");
        return if h != 0 { format!("{days} {}", plural(h, "hour", "hours")) } else { days };
    }
    if h > 0 {
        let hours = plural(h, "hour", "hours");
        return if m != 0 { format!("{hours} {m} min") } else { hours };
    }
    format!("{} min", m.max(1))
}

/// `timeLeftWords`.
pub fn time_left_words(s: f64) -> String {
    format!("{} left", remain_words(s))
}

/// `QuestTracker.frame()`: the tracked quest's card.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TrackerFrame {
    pub title: String,
    pub main: bool,
    /// Tracked (the filled diamond) rather than only followed.
    pub pinned: bool,
    /// The objective's or the latest entry's opening (`entryOpening`, at most 64 characters).
    pub opening: String,
    pub where_: String,
    pub note: String,
    /// "Main Quest - 2 days left", or empty.
    pub time: String,
    pub urgent: bool,
}

/// The card's box at the top right of the 320x200 screen.
pub const TRACKER_RECT: [f64; 4] = [196.0, 2.0, 122.0, 0.0];
const LINE_H: f64 = 9.0;
const BAND: [f64; 4] = [0.05, 0.04, 0.03, 0.75];

/// `drawQuestTracker`: the card, its height grown to its lines. Answers the card's virtual bottom (where the next
/// HUD face may stand), or none when there is no card.
pub fn draw_quest_tracker(
    out: &mut Quads,
    frame: Option<&TrackerFrame>,
    width: f64,
    height: f64,
    font: &Font,
) -> Option<f64> {
    draw_quest_tracker_at(out, frame, width, height, font, TRACKER_RECT[1])
}

/// The card's top in window pixels (the `.qtrack` style's `top: 92px`): fixed, whatever the popup rows show.
pub const TRACKER_TOP_PX: f64 = 92.0;

/// [`TRACKER_TOP_PX`] in virtual pixels for a `width` x `height` window, never above [`TRACKER_RECT`]'s top.
pub fn tracker_top(width: f64, height: f64) -> f64 {
    let m = native_metrics(width, height);
    ((TRACKER_TOP_PX - m.oy) / m.s).max(TRACKER_RECT[1])
}

/// [`draw_quest_tracker`] with its top at `y` (virtual pixels).
pub fn draw_quest_tracker_at(
    out: &mut Quads,
    frame: Option<&TrackerFrame>,
    width: f64,
    height: f64,
    font: &Font,
    y: f64,
) -> Option<f64> {
    let f = frame?;
    let m = native_metrics(width, height);
    let [x, _, w, _] = TRACKER_RECT;
    let mark = if f.pinned { "*" } else { "o" };
    let mut lines: Vec<(String, [f64; 4])> = vec![(
        fit(font, &format!("{mark} {}", f.title), w - 4.0),
        if f.main { TITLE_COLOR } else { DEFAULT_TEXT_COLOR },
    )];
    for (text, color) in [(&f.opening, DEFAULT_TEXT_COLOR), (&f.where_, DIM_COLOR), (&f.note, DIM_COLOR)] {
        for l in wrap_text(&font.fnt, text, w - 4.0).into_iter().filter(|l| !l.is_empty()) {
            lines.push((l, color));
        }
    }
    if !f.time.is_empty() {
        lines.push((fit(font, &f.time, w - 4.0), if f.urgent { BAD_COLOR } else { DIM_COLOR }));
    }
    let h = lines.len() as f64 * LINE_H + 3.0;
    draw_rect(out, m, x, y, w, h, BAND);
    for (i, (l, color)) in lines.iter().enumerate() {
        shadow_text(out, font, l, m, x + 2.0, y + 2.0 + i as f64 * LINE_H, Label { color: *color, ..Label::default() });
    }
    Some(y + h)
}

/// One notice: its lines (the first is the kind or the title) and its time left.
#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub id: u64,
    pub lines: Vec<String>,
    pub left: f64,
}

/// A stack of timed notices, oldest first, capped: the herald's and the level notices'.
#[derive(Debug, Clone, PartialEq)]
pub struct Notices {
    pub rows: Vec<Notice>,
    pub seconds: f64,
    pub max: usize,
}

impl Notices {
    pub fn herald() -> Self {
        Notices { rows: Vec::new(), seconds: HERALD_SECONDS, max: HERALD_MAX }
    }

    pub fn level() -> Self {
        Notices { rows: Vec::new(), seconds: NOTICE_SECONDS, max: NOTICE_MAX }
    }

    /// News for notice `id`: it replaces that notice's words and goes to the back with a full clock; past the cap
    /// the oldest goes (the herald's rank order is the caller's, by what it pushes).
    pub fn push(&mut self, id: u64, lines: Vec<String>) {
        self.rows.retain(|r| r.id != id);
        self.rows.push(Notice { id, lines, left: self.seconds });
        while self.rows.len() > self.max {
            self.rows.remove(0);
        }
    }

    /// `dt` real seconds of a showing HUD.
    pub fn tick(&mut self, dt: f64) {
        if dt > 0.0 {
            self.rows.iter_mut().for_each(|r| r.left -= dt);
            self.rows.retain(|r| r.left > 0.0);
        }
    }

    /// The notices down from virtual `top`, each a band with its lines centred; the first line in the title colour.
    pub fn draw(&self, out: &mut Quads, m: Metrics, font: &Font, top: f64) {
        let (x, w) = (60.0, 200.0);
        let mut y = top;
        for r in &self.rows {
            let h = r.lines.len() as f64 * LINE_H + 3.0;
            draw_rect(out, m, x, y, w, h, BAND);
            for (i, l) in r.lines.iter().enumerate() {
                let color = if i == 0 { TITLE_COLOR } else { DEFAULT_TEXT_COLOR };
                let label = Label { color, center_in: Some(w), ..Label::default() };
                shadow_text(out, font, &fit(font, l, w - 4.0), m, x, y + 2.0 + i as f64 * LINE_H, label);
            }
            y += h + 2.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_top_is_92_window_pixels() {
        for (w, h) in [(1280.0, 720.0), (1920.0, 1080.0), (640.0, 400.0)] {
            let m = native_metrics(w, h);
            assert!((m.oy + tracker_top(w, h) * m.s - TRACKER_TOP_PX).abs() < 1e-9, "{w}x{h}");
        }
        // a letterbox taller than 92 px keeps the card at the panel's own top
        assert_eq!(tracker_top(1280.0, 1024.0), TRACKER_RECT[1]);
    }

    #[test]
    fn notices_time_out_and_cap() {
        let mut n = Notices::herald();
        for id in 0..4 {
            n.push(id, vec![format!("q{id}")]);
        }
        assert_eq!(n.rows.iter().map(|r| r.id).collect::<Vec<_>>(), vec![1, 2, 3]);
        n.tick(3.0);
        n.push(2, vec!["again".into()]);
        n.tick(4.5);
        assert_eq!(n.rows.iter().map(|r| r.id).collect::<Vec<_>>(), vec![2]);
    }
}
