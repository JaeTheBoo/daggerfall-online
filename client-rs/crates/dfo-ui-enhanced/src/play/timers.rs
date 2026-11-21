//! The timers (`src/ui/enhanced/enhancedTimers.js`, its sheet `src/ui/enhanced/enhancedStyle.js` `.px-timers*`): the hourglass beside
//! the pause face's profile mark, and the window it opens - the provinces' turns, the gates, the sea serpent, the
//! Abyss Dungeon, the Starfall, the Sky-Ketch, the raids, the battles and the resets, in groups a bar of chips picks
//! between, each row with its countdown, its local time and (an Elite row) its door to the boards.
//!
//! Departures, each named:
//! - The rows, their countdowns and their local times come in ready (`eventTimerRows`, `timerText`, `localWhenText`
//!   are the systems' own); the window's tick is the app's.
//! - The hourglass is drawn in fills from its picture's brass frame and sand, not its SVG.
//! - The list scrolls by `scroll` (pixels), the app's wheel over the `Scroll` hit.

use crate::kit::{Ink, Look, Rect, Role};
use crate::sheet::{Align, Face, Sheet, View};
use crate::tones::{alpha, c};

use super::paint::{fit, ink, upper, width};

/// A row's door -> its button's words.
pub const TIMER_DOOR_TEXT: [(&str, &str); 1] = [("board", "Boards")];
/// A row's kinds, each with its mark's colour.
pub const TIMER_KINDS: [&str; 11] =
    ["gate", "serpent", "super", "star", "ketch", "elite", "raid", "battle", "seat", "reset", "front"];
pub const TIMERS_TITLE: &str = "Timers";
pub const TIMERS_LEAD: &str = "Times are shown in your local time. The countdowns update live.";
pub const TIMERS_EMPTY: &str = "The world's clock cannot be read right now.";
pub const TIMERS_NOW: &str = "Now";
pub const TIMERS_CLOSE: &str = "Close";

/// A group's head.
pub fn timer_group_title(id: &str) -> &'static str {
    match id {
        "world" => "World events",
        "spire" => "The Battlespire",
        "raids" => "Town raids",
        "seats" => "Seats and battles",
        "resets" => "Resets",
        _ => "",
    }
}

/// A group's chip in the bar.
pub fn timer_group_chip(id: &str) -> &'static str {
    match id {
        "all" => "All",
        "world" => "World",
        "spire" => "Spire",
        "raids" => "Raids",
        "seats" => "Seats",
        "resets" => "Resets",
        _ => "",
    }
}

/// A door's button words.
pub fn door_text(door: &str) -> Option<&'static str> {
    TIMER_DOOR_TEXT.iter().find(|(k, _)| *k == door).map(|(_, v)| *v)
}

/// A kind's mark colour (`--tm-kind`).
pub fn kind_colour(kind: &str) -> &'static str {
    match kind {
        "gate" => "#e2554c",
        "serpent" => "#3fd6c6",
        "super" => "#e8b24a",
        "star" => "#b9a2ff",
        "ketch" => "#7cc4ff",
        "raid" => "#f2c46b",
        "battle" => "#d98074",
        "front" => "#8fd17a",
        "seat" => "#c08a3e",
        "reset" => "#85a8a1",
        "elite" => "#ffd56a",
        _ => "#9c937d",
    }
}

/// "{n} under way".
pub fn under_way(n: usize) -> String {
    format!("{n} under way")
}

/// The local time's line: "ends {when}" while live, "at {when}" before.
pub fn when_line(live: bool, when: &str) -> String {
    if live {
        format!("ends {when}")
    } else {
        format!("at {when}")
    }
}

/// One row, ready to show.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimerRow {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub place: Option<String>,
    pub detail: Option<String>,
    pub live: bool,
    /// `timerText(at - now)`.
    pub count: String,
    /// `localWhenText(at)`.
    pub when: String,
    pub door: Option<String>,
}

/// A group: its id, its rows, how many are under way.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimerGroup {
    pub id: String,
    pub rows: Vec<TimerRow>,
    pub live: usize,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct TimersData {
    /// The groups with rows (`timerGroups`); none offline.
    pub groups: Vec<TimerGroup>,
    /// "all" or a group's id.
    pub showing: String,
    pub scroll: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimersRequest {
    /// The hourglass.
    Open,
    Close,
    /// A chip: show this group (its list from its top).
    Group(String),
    /// A row's door (the boards').
    Door(String),
    /// The wheel over the list.
    Scroll,
}

/// Escape closes the window.
pub fn key(escape: bool) -> Option<TimersRequest> {
    escape.then_some(TimersRequest::Close)
}

/// The group shown: the one asked, or all where it has no rows now.
pub fn showing(d: &TimersData) -> String {
    if d.showing != "all" && d.groups.iter().any(|g| g.id == d.showing) {
        d.showing.clone()
    } else {
        "all".into()
    }
}

/// The hourglass's box: just left of the profile mark, centred on it (`placeBeside`).
pub fn place_beside(profile: Rect, mark_w: f64, mark_h: f64, gap: f64) -> Rect {
    Rect::new(profile.x - gap - mark_w, (profile.y + (profile.h - mark_h) / 2.0).round(), mark_w, mark_h)
}

/// The hourglass button beside the profile mark.
pub fn mark_sheet(v: &View, profile: Rect, open: bool) -> Sheet<TimersRequest> {
    let mut s = Sheet::new();
    let r = place_beside(profile, 39.0, 44.0, 10.0);
    let lit = open || v.look_at(r).hover;
    let brass = c(if lit { "#f3cf86" } else { "#c08a3e" });
    let g = Rect::new(r.x + 6.0, r.y + 4.0, 27.0, 36.0);
    s.fill(g.shift(2.0, 2.0), c("rgba(0,0,0,0.8)"));
    s.fill(Rect::new(g.x, g.y, g.w, 3.0), brass);
    s.fill(Rect::new(g.x, g.bottom() - 3.0, g.w, 3.0), brass);
    for i in 0..5 {
        let inset = 3.0 + i as f64 * 3.0;
        let w = g.w - 2.0 * inset;
        s.fill(Rect::new(g.x + inset, g.y + 3.0 + i as f64 * 3.0, w, 3.0), alpha(c("#d8cfae"), 0.35));
        s.fill(Rect::new(g.x + inset, g.bottom() - 6.0 - i as f64 * 3.0, w, 3.0), c("#e8c170"));
    }
    s.hit(r, TimersRequest::Open);
    s
}

/// The window.
pub fn sheet(v: &View, d: &TimersData) -> Sheet<TimersRequest> {
    let mut s = Sheet::new();
    s.backdrop(v.screen());
    s.fill(v.screen(), c("rgba(8,10,15,0.6)"));
    let ww = (560.0f64).min(v.w * 0.94);
    let wh = (680.0f64).min(v.h * 0.86);
    let win = v.screen().centre(ww, wh);
    s.boxed(win, Role::Window, Look::REST);
    let body = Rect::new(win.x + 24.0, win.y + 20.0, win.w - 48.0, win.h - 42.0);
    let k = v.kit();
    // the head: the title and Close
    let (head, rest) = body.cut_top(36.0);
    s.text(
        head.x,
        head.y + (head.h - v.measure.line_h(Face::Title)) / 2.0,
        upper(TIMERS_TITLE),
        Face::Title,
        ink(v, "#efe8d6"),
        Align::Left,
    );
    let cw = width(v, Face::Body, TIMERS_CLOSE) + 28.0;
    s.button(
        v,
        Rect::new(head.right() - cw, head.y, cw, 34.0),
        TIMERS_CLOSE,
        Role::Button,
        Look::REST,
        TimersRequest::Close,
    );
    let mut y = rest.y + 6.0;
    let lead_h = s.para(v, Rect::new(body.x, y, body.w, 0.0), TIMERS_LEAD, Face::Small, k.dim());
    y += lead_h + 4.0 + 10.0;
    let show = showing(d);
    let all_n: usize = d.groups.iter().map(|g| g.rows.len()).sum();
    let all_live: usize = d.groups.iter().map(|g| g.live).sum();
    if !d.groups.is_empty() {
        let mut chips: Vec<(String, usize, usize)> = vec![("all".into(), all_n, all_live)];
        chips.extend(d.groups.iter().map(|g| (g.id.clone(), g.rows.len(), g.live)));
        let ch = if v.w <= 860.0 { 44.0 } else { 30.0 };
        let mut x = body.x;
        for (id, n, live) in chips {
            let word = upper(timer_group_chip(&id));
            let w = width(v, Face::Small, &word) + 6.0 + width(v, Face::Small, "00") + 16.0;
            if x + w > body.right() {
                x = body.x;
                y += ch + 6.0;
            }
            let r = Rect::new(x, y, w, ch);
            let on = id == show;
            let look = Look { on, ..v.look_at(r) };
            s.boxed(r, Role::Tab, look);
            if on {
                s.fill(r.inset(2.0), c("#c08a3e"));
            }
            if live > 0 {
                s.fill(
                    Rect::new(r.x + 2.0, r.bottom() - 5.0, r.w - 4.0, 3.0),
                    c(if on { "#0a0c11" } else { "#9fe8b4" }),
                );
            }
            // dark on gold takes no shadow or outline: either smears the small face
            let col =
                if on { Ink { color: c("#0a0c11"), shadow: None, outline: false } } else { k.ink(Role::Tab, look) };
            let ty = (r.y + (r.h - v.measure.line_h(Face::Small)) / 2.0 + 1.0).floor();
            s.text(r.x + 8.0, ty, word, Face::Small, col, Align::Left);
            s.text(r.right() - 8.0, ty, n.to_string(), Face::Small, col, Align::Right);
            s.hit(r, TimersRequest::Group(id));
            x += w + 6.0;
        }
        y += ch + 8.0;
    }
    let list = Rect::new(body.x, y, body.w, body.bottom() - y);
    s.hit(list, TimersRequest::Scroll);
    if d.groups.is_empty() {
        s.para(v, list, TIMERS_EMPTY, Face::Small, k.dim());
        return s;
    }
    let hh = v.measure.line_h(Face::Small);
    let shown: Vec<&TimerGroup> = d.groups.iter().filter(|g| show == "all" || g.id == show).collect();
    let content = content_height(v, &shown);
    let scroll = d.scroll.clamp(0.0, (content - list.h).max(0.0));
    let mut ly = list.y - scroll;
    let visible = |top: f64, h: f64| top + h > list.y && top < list.bottom();
    s.clip(list);
    for g in shown {
        ly += 16.0;
        if visible(ly, hh) {
            s.text(list.x, ly, upper(timer_group_title(&g.id)), Face::Small, ink(v, "#c08a3e"), Align::Left);
            if g.live > 0 {
                s.text(list.right(), ly, upper(&under_way(g.live)), Face::Small, ink(v, "#9fe8b4"), Align::Right);
            }
        }
        ly += hh + 6.0;
        for r in &g.rows {
            let rh = row_height(v, r);
            let row = Rect::new(list.x, ly, list.w, rh);
            if visible(ly, rh) {
                draw_row(v, &mut s, r, row);
            }
            ly += rh;
        }
    }
    s.unclip();
    // the thumb says there is more: its share of the track is the share shown
    if content > list.h {
        let th = (list.h * list.h / content).max(16.0);
        let ty = list.y + (list.h - th) * scroll / (content - list.h);
        s.fill(Rect::new(list.right() - 3.0, ty, 3.0, th), c("rgba(192,138,62,0.6)"));
    }
    s
}

/// The list's whole height, for the scroll's clamp (the app clamps its wheel by it too).
pub fn content_height(v: &View, groups: &[&TimerGroup]) -> f64 {
    let hh = v.measure.line_h(Face::Small);
    dfo_js::sum(groups.iter().map(|g| 16.0 + hh + 6.0 + dfo_js::sum(g.rows.iter().map(|r| row_height(v, r)))))
}

fn row_height(v: &View, r: &TimerRow) -> f64 {
    let lines = 1.0 + r.place.is_some() as u8 as f64 + r.detail.is_some() as u8 as f64;
    let text = v.measure.line_h(Face::Body) + (lines - 1.0) * (v.measure.line_h(Face::Small) + 2.0);
    let clock = v.measure.line_h(Face::Body)
        + v.measure.line_h(Face::Small)
        + 2.0
        + if r.live { v.measure.line_h(Face::Small) + 2.0 } else { 0.0 };
    text.max(clock) + 18.0 + 1.0
}

fn draw_row(v: &View, s: &mut Sheet<TimersRequest>, t: &TimerRow, r: Rect) {
    if t.live {
        s.fill(r, c("rgba(192,138,62,0.08)"));
    }
    s.fill(Rect::new(r.x, r.bottom() - 1.0, r.w, 1.0), c("rgba(125,116,96,0.25)"));
    let door = t.door.as_deref().and_then(door_text);
    let door_w = door.map(|w| width(v, Face::Body, w) + 28.0 + 12.0).unwrap_or(0.0);
    let clock_w = width(v, Face::Body, &t.count).max(width(v, Face::Small, &when_line(t.live, &t.when))) + 4.0;
    let text_x = r.x + 14.0;
    let text_w = r.w - 14.0 - 10.0 - clock_w - 12.0 - door_w;
    let mut y = r.y + 9.0;
    // the kind's mark before the name
    let lh = v.measure.line_h(Face::Body);
    let mark = Rect::new(r.x + 2.0, y + lh / 2.0 - 3.0, 6.0, 6.0);
    s.fill(mark, c(kind_colour(&t.kind)));
    s.text(text_x, y, fit(v, Face::Body, &t.title, text_w), Face::Body, ink(v, "#efe8d6"), Align::Left);
    y += lh;
    for (line, col) in [(&t.place, "#a89f88"), (&t.detail, "#9a9486")] {
        if let Some(l) = line {
            y += 2.0;
            s.text(text_x, y, fit(v, Face::Small, l, text_w), Face::Small, ink(v, col), Align::Left);
            y += v.measure.line_h(Face::Small);
        }
    }
    let cx = r.right() - 10.0 - door_w;
    let mut cy = r.y + 9.0;
    if t.live {
        s.text(cx, cy, upper(TIMERS_NOW), Face::Small, ink(v, "#9fe8b4"), Align::Right);
        cy += v.measure.line_h(Face::Small) + 2.0;
    }
    s.text(cx, cy, t.count.clone(), Face::Body, ink(v, if t.live { "#9fe8b4" } else { "#f3cf86" }), Align::Right);
    cy += lh + 2.0;
    s.text(cx, cy, when_line(t.live, &t.when), Face::Small, ink(v, "#9a9486"), Align::Right);
    if let (Some(word), Some(kind)) = (door, &t.door) {
        let b = Rect::new(r.right() - 10.0 - (door_w - 12.0), r.y + (r.h - 32.0) / 2.0, door_w - 12.0, 32.0);
        s.button(v, b, word, Role::Button, Look::REST, TimersRequest::Door(kind.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::paint::testing::{assert_inside, view};
    use crate::sheet::Item;
    use crate::skin::Skin;

    pub fn sample() -> TimersData {
        let row = |id: &str, kind: &str, title: &str, live: bool, door: Option<&str>| TimerRow {
            id: id.into(),
            kind: kind.into(),
            title: title.into(),
            place: Some("Daggerfall".into()),
            detail: None,
            live,
            count: "01:12:09".into(),
            when: "21:40".into(),
            door: door.map(String::from),
        };
        TimersData {
            groups: vec![
                TimerGroup {
                    id: "world".into(),
                    rows: vec![
                        row("g", "gate", "Oblivion Gate", true, None),
                        row("s", "serpent", "Sea Serpent", false, None),
                    ],
                    live: 1,
                },
                TimerGroup {
                    id: "spire".into(),
                    rows: vec![row("e", "elite", "Elite Breach", false, Some("board"))],
                    live: 0,
                },
            ],
            showing: "all".into(),
            scroll: 0.0,
        }
    }

    #[test]
    fn window_stays_inside_and_presses_land() {
        for skin in [Skin::Enhanced, Skin::EnhancedPlus] {
            for (w, h) in [(960.0, 600.0), (640.0, 480.0)] {
                let v = view(w, h, skin);
                let s = sheet(&v, &sample());
                assert_inside(&v, &s);
                let hits = s.hits();
                for want in
                    [TimersRequest::Close, TimersRequest::Group("spire".into()), TimersRequest::Door("board".into())]
                {
                    let (r, _) = hits.iter().find(|(_, q)| *q == want).unwrap_or_else(|| panic!("{want:?}"));
                    assert_eq!(s.hit_at(r.x + r.w / 2.0, r.y + r.h / 2.0), Some(want));
                }
            }
        }
        let empty = TimersData { showing: "spire".into(), ..TimersData::default() };
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        assert!(sheet(&v, &empty).words().contains(&TIMERS_EMPTY));
        assert_eq!(showing(&empty), "all");
        assert_eq!(
            mark_sheet(&v, Rect::new(700.0, 12.0, 120.0, 44.0), false).hit_at(680.0, 30.0),
            Some(TimersRequest::Open)
        );
    }

    #[test]
    fn a_long_list_scrolls_clipped_and_clamped() {
        let v = view(960.0, 600.0, Skin::EnhancedPlus);
        let mut d = sample();
        let row = d.groups[1].rows[0].clone();
        d.groups[1].rows = (0..12).map(|i| TimerRow { id: format!("e{i}"), ..row.clone() }).collect();
        let s = sheet(&v, &d);
        assert!(s.items.iter().any(|i| matches!(i, Item::Clip { r: Some(_) })));
        let doors = |s: &Sheet<TimersRequest>| {
            s.hits().into_iter().filter(|(_, q)| matches!(q, TimersRequest::Door(_))).count()
        };
        let first = doors(&s);
        assert!(first < 12, "the fold hides some rows");
        // past the end the scroll clamps: the last rows stand, their doors land
        d.scroll = 1e6;
        let end = sheet(&v, &d);
        let (r, q) = end.hits().into_iter().rev().find(|(_, q)| matches!(q, TimersRequest::Door(_))).unwrap();
        assert_eq!(end.hit_at(r.x + r.w / 2.0, r.y + r.h / 2.0), Some(q));
        assert_inside(&v, &end);
    }
}
