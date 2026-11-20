//! Ports `src/ui/enhanced/enhancedSeason.js`: the laurel beside the envelope on the pause face, and the Season window
//! it opens - each section's title, its count down and its moment, its rows with their standing, and a row's door.
//!
//! Departures: the sections come in already built (`seasonBookModel` belongs to `src/systems/seasonBook.js`, the app's);
//! `when` is the moment already said in the player's clock (`seasonWhenText` reads the browser's Intl). The window
//! stands at its largest height (the JS sizes it to its rows, up to the same cap) and scrolls by `scroll`. The laurel's
//! placing beside the other marks (`anchorSeason`) is the pause face's (enhanced_menu).

use crate::kit::{Look, Rect, Role};
use crate::menu::parts::{act_w, clip, px_window, stage_veil, Act, Flow, ACT_H};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::c;

/// `SEASON_TICK_MS`: how often the open window counts down.
pub const SEASON_TICK_MS: u64 = 1000;

/// A row's door (`SEASON_DOOR_TEXT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeasonDoor {
    Arena,
    Spire,
}

impl SeasonDoor {
    pub fn words(self) -> &'static str {
        match self {
            SeasonDoor::Arena => "Arena",
            SeasonDoor::Spire => "Boards",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeasonRow {
    pub id: String,
    pub name: String,
    pub standing: Option<String>,
    pub about: String,
    pub door: Option<SeasonDoor>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeasonSection {
    pub id: String,
    pub title: String,
    pub sub: String,
    pub lead: Option<String>,
    pub foot: Option<String>,
    /// Milliseconds to the section's moment (`s.at - now`).
    pub left_ms: f64,
    /// The moment in the player's own clock.
    pub when: String,
    /// `atLabel === 'opens'`: the moment opens the section, else it ends it.
    pub opens: bool,
    pub rows: Vec<SeasonRow>,
}

/// What the window shows: `None` while the world's clock cannot be read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SeasonData {
    pub sections: Option<Vec<SeasonSection>>,
    pub scroll: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeasonRequest {
    Close,
    Door(SeasonDoor),
    /// The laurel on the pause face.
    Open,
}

/// `seasonLeftText`: "31d 04h", "4:07:09", "4:07".
pub fn season_left_text(ms: f64) -> String {
    let s = if ms.is_finite() { (ms / 1000.0).ceil().max(0.0) as u64 } else { 0 };
    let (d, h, m, sec) = (s / 86400, (s % 86400) / 3600, (s % 3600) / 60, s % 60);
    if d > 0 {
        format!("{d}d {h:02}h")
    } else if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m}:{sec:02}")
    }
}

/// The section's moment line (`season.book.opens` / `season.book.ends`).
pub fn season_when_line(opens: bool, when: &str) -> String {
    if opens {
        format!("opens {when}")
    } else {
        format!("ends {when}")
    }
}

/// `seasonMark`: the laurel, a 44px press.
pub fn mark(v: &View, r: Rect, open: bool) -> Sheet<SeasonRequest> {
    let mut s = Sheet::new();
    let look = Look { on: open, ..v.look_at(r) };
    let leaf = if look.hover || look.on { c(crate::tones::frame::BRASS_HI) } else { c(crate::tones::frame::BRASS) };
    // the wreath: two arcs of leaves, drawn as stepped pixels
    let cx = r.x + r.w / 2.0;
    for i in 0..5 {
        let y = r.y + 10.0 + i as f64 * 5.0;
        let dx = 10.0 - (i as f64 - 2.0).abs() * 2.0;
        s.fill(Rect::new(cx - dx - 3.0, y, 4.0, 4.0), leaf);
        s.fill(Rect::new(cx + dx - 1.0, y, 4.0, 4.0), leaf);
    }
    s.fill(Rect::new(cx - 2.0, r.y + 34.0, 4.0, 3.0), leaf);
    s.hit(r, SeasonRequest::Open);
    s
}

/// `seasonWindow`.
pub fn sheet(v: &View, d: &SeasonData) -> Sheet<SeasonRequest> {
    let mut s = Sheet::new();
    stage_veil(&mut s, v);
    let win = px_window(v.screen(), 660.0, (v.h * 0.88).min(700.0));
    s.boxed(win, Role::Window, Look::REST);
    let narrow = v.w <= 560.0;
    let body = if narrow { win.inset(16.0) } else { Rect::new(win.x + 24.0, win.y + 20.0, win.w - 48.0, win.h - 42.0) };
    let k = v.kit();
    let close = Act::new("Close", SeasonRequest::Close);
    let cw = act_w(v, &close.label);
    let (head, rest) = body.cut_top(ACT_H);
    s.text(
        head.x,
        head.y + (ACT_H - v.measure.line_h(Face::Title)) / 2.0,
        "SEASON",
        Face::Title,
        k.body(),
        Align::Left,
    );
    crate::menu::parts::press(&mut s, v, Rect::new(head.right() - cw, head.y, cw, ACT_H), &close);
    let mut f = Flow::new(rest, d.scroll);
    let Some(sections) = &d.sections else {
        f.gap(12.0);
        f.para(&mut s, v, "The world's clock can't be read right now.", Face::Small, k.dim());
        return s;
    };
    let accent = c(crate::tones::frame::BRASS_HI);
    for sec in sections {
        f.gap(14.0);
        if let Some(r) = f.take(1.0, 11.0) {
            s.fill(r, c("rgba(192,138,62,0.35)"));
        }
        let left = season_left_text(sec.left_ms);
        let when = season_when_line(sec.opens, &sec.when);
        let clock_w = v.measure.width(Face::Body, &left).max(v.measure.width(Face::Small, &when));
        let lb = v.measure.line_h(Face::Body);
        let ls = v.measure.line_h(Face::Small);
        if let Some(r) = f.take(lb + ls + 2.0, 6.0) {
            let tw = r.w - clock_w - 12.0;
            s.text(r.x, r.y, clip(v, Face::Body, &sec.title.to_uppercase(), tw), Face::Body, k.brass(), Align::Left);
            s.text(r.x, r.y + lb + 2.0, clip(v, Face::Small, &sec.sub, tw), Face::Small, k.dim(), Align::Left);
            s.text(r.right(), r.y, left, Face::Body, k.tinted(accent), Align::Right);
            s.text(r.right(), r.y + lb + 2.0, when, Face::Small, k.dim(), Align::Right);
        }
        if let Some(lead) = &sec.lead {
            f.para(&mut s, v, lead, Face::Small, k.tinted(c("#cfc6ad")));
        }
        for (i, row) in sec.rows.iter().enumerate() {
            let door = row.door.map(|dd| Act::new(dd.words(), SeasonRequest::Door(dd)));
            let dw = door.as_ref().map(|a| act_w(v, &a.label) + 12.0).unwrap_or(0.0);
            let tw = f.area.w - 14.0 - dw;
            let about = v.measure.wrap(Face::Small, &row.about, tw);
            let h = (lb + 2.0 + about.len() as f64 * ls).max(if door.is_some() { 44.0 } else { 0.0 }) + 14.0;
            if let Some(r) = f.take(h, 0.0) {
                s.fill(Rect::new(r.x + 2.0, r.y + 12.0, 5.0, 5.0), accent);
                let tx = r.x + 14.0;
                s.text(tx, r.y + 7.0, row.name.clone(), Face::Body, k.body(), Align::Left);
                if let Some(st) = &row.standing {
                    s.text(tx + tw, r.y + 7.0, st.clone(), Face::Small, k.tinted(accent), Align::Right);
                }
                for (j, line) in about.iter().enumerate() {
                    s.text(tx, r.y + 9.0 + lb + j as f64 * ls, line.clone(), Face::Small, k.dim(), Align::Left);
                }
                if let Some(a) = &door {
                    let br = Rect::new(r.right() - dw + 12.0, r.y + (h - 44.0) / 2.0, dw - 12.0, 44.0);
                    crate::menu::parts::press(&mut s, v, br, a);
                }
                if i + 1 < sec.rows.len() {
                    s.fill(Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), c("rgba(125,116,96,0.25)"));
                }
            }
        }
        if let Some(foot) = &sec.foot {
            f.gap(8.0);
            f.para(&mut s, v, foot, Face::Small, k.dim());
        }
    }
    s
}

/// Escape closes the window (src/ui/enhanced/enhancedMenu.js onKey: the season window before the pause face's resume).
pub fn key(escape: bool) -> Option<SeasonRequest> {
    escape.then_some(SeasonRequest::Close)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheet::MonoMeasure;
    use crate::skin::{Dress, Skin};

    fn sample() -> SeasonData {
        SeasonData {
            sections: Some(vec![SeasonSection {
                id: "arena".into(),
                title: "Arena season".into(),
                sub: "Season 3".into(),
                lead: Some("The best fighters of the season.".into()),
                foot: None,
                left_ms: 3_000_000.0,
                when: "Sat 21 Nov 18:00".into(),
                opens: false,
                rows: vec![SeasonRow {
                    id: "rank".into(),
                    name: "Your rank".into(),
                    standing: Some("#12".into()),
                    about: "Win duels to climb.".into(),
                    door: Some(SeasonDoor::Arena),
                }],
            }]),
            scroll: 0.0,
        }
    }

    #[test]
    fn left_text_matches_the_hourglass() {
        assert_eq!(season_left_text(31.0 * 86400e3 + 4.0 * 3600e3), "31d 04h");
        assert_eq!(season_left_text((4 * 3600 + 7 * 60 + 9) as f64 * 1e3), "4:07:09");
        assert_eq!(season_left_text(247e3), "4:07");
        assert_eq!(season_left_text(-5.0), "0:00");
    }

    #[test]
    fn the_door_and_close_land_and_stay_inside() {
        let m = MonoMeasure { glyph: 6.0 };
        for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
            let v = View::new(w, h, Dress::new(Skin::EnhancedPlus, None), &m);
            let s = sheet(&v, &sample());
            let reqs: Vec<_> = s
                .hits()
                .into_iter()
                .map(|(r, q)| {
                    assert!(r.x >= 0.0 && r.right() <= w && r.bottom() <= h, "{r:?}");
                    q
                })
                .collect();
            assert_eq!(reqs, vec![SeasonRequest::Close, SeasonRequest::Door(SeasonDoor::Arena)]);
        }
        let v = View::new(960.0, 600.0, Dress::new(Skin::Enhanced, None), &m);
        let none = sheet(&v, &SeasonData::default());
        assert!(none.words().contains(&"The world's clock can't be read right now."));
    }
}
