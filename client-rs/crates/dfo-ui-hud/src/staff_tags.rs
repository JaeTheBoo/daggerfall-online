//! The staff view's tags over players, ported from `src/ui/staffTags.js`: a plate over each player in range (the name in
//! cyan, the flag's words in its urgency's colour), a crowd's box that opens its list on hover or a press, the "+N
//! more" line, the monster and review lines, and the picked player's menu. A pick answers [`StaffTagPress::Pick`] with
//! the player's id; the menu's rows are the chat menu's own, run by the app.

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{border, disc, fill, in_rect, line, rgb, text, text_w};

/// `STAFF_TAG_COLORS`.
pub const NAME: [f64; 4] = rgb(0x7fe3f0, 1.0);
pub const PLATE: [f64; 4] = [16.0 / 255.0, 19.0 / 255.0, 23.0 / 255.0, 0.86];
pub const HIGH: [f64; 4] = rgb(0xe0503c, 1.0);
pub const MEDIUM: [f64; 4] = rgb(0xe0a43c, 1.0);
pub const LOW: [f64; 4] = rgb(0x9a9a9a, 1.0);
pub const PLAIN: [f64; 4] = rgb(0xd8cfae, 1.0);
pub const MONSTER_LINE: [f64; 4] = [224.0 / 255.0, 80.0 / 255.0, 60.0 / 255.0, 0.7];
pub const REVIEW: [f64; 4] = rgb(0xff5252, 1.0);
const EDGE: [f64; 4] = [127.0 / 255.0, 227.0 / 255.0, 240.0 / 255.0, 0.35];
const SIZE: f64 = 12.0;
const ROW_H: f64 = 15.0;

/// A line's kind: an Admin's monster line, a reported player's waiting on review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaffLine {
    Monster,
    Review,
}

/// `inkOf`: a row's words in its urgency's colour.
pub fn ink_of(level: &str) -> [f64; 4] {
    match level {
        "high" => HIGH,
        "medium" => MEDIUM,
        "low" => LOW,
        _ => PLAIN,
    }
}

/// One player in a tag.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub line: String,
    pub level: String,
}

/// A tag (one member) or a crowd's box (more), standing over `(x, y)` (its bottom middle).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Group {
    pub key: String,
    pub x: f64,
    pub y: f64,
    pub members: Vec<Member>,
}

/// One row of the picked player's menu: a row with its own `menu` opens that level in place.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MenuRow {
    pub label: String,
    pub menu: Vec<MenuRow>,
}

/// A press on the tags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaffTagPress {
    /// A player picked: the app asks for their menu.
    Pick(String),
    /// A menu row run, by its path of indices through the levels.
    Run(Vec<usize>),
}

#[derive(Debug, Clone, PartialEq)]
enum Hit {
    Pick(String),
    Crowd(String),
    Row(usize),
    Close,
}

/// The open menu: its title, its rows, where it stands and the path to the level shown.
type OpenMenu = (String, Vec<MenuRow>, (f64, f64), Vec<usize>);

/// The tags' state: which crowds are pinned open or hovered, the open menu.
#[derive(Debug, Clone, Default)]
pub struct StaffTags {
    pinned: Vec<String>,
    hover: Option<String>,
    menu: Option<OpenMenu>,
    at: (f64, f64),
    hits: Vec<([f64; 4], Hit)>,
}

fn plate(out: &mut Quads, r: [f64; 4]) {
    fill(out, r, PLATE);
    border(out, r, 1.0, EDGE);
}

impl StaffTags {
    /// `menu`: opens a picked player's menu where the pick was pressed (or at `where_`).
    pub fn open_menu(&mut self, title: &str, rows: Vec<MenuRow>, where_: Option<(f64, f64)>) {
        self.menu = (!rows.is_empty()).then(|| (title.to_string(), rows, where_.unwrap_or(self.at), Vec::new()));
    }

    /// The menu shut (Close, a run, or `hide`).
    pub fn shut(&mut self) {
        self.menu = None;
    }

    /// The pointer moved: a crowd under it opens its list.
    pub fn hover(&mut self, px: f64, py: f64) {
        self.hover = self.hits.iter().rev().find(|(r, h)| in_rect(*r, px, py) && matches!(h, Hit::Crowd(_))).and_then(
            |(_, h)| match h {
                Hit::Crowd(k) => Some(k.clone()),
                _ => None,
            },
        );
    }

    /// A tag, a crowd or the menu stands under `(px, py)` (so a press there is the tags').
    pub fn holds(&self, px: f64, py: f64) -> bool {
        self.hits.iter().any(|(r, _)| in_rect(*r, px, py))
    }

    /// A press at `(px, py)`.
    pub fn press(&mut self, px: f64, py: f64) -> Option<StaffTagPress> {
        let hit = self.hits.iter().rev().find(|(r, _)| in_rect(*r, px, py))?.1.clone();
        match hit {
            Hit::Pick(id) => {
                self.at = (px, py);
                Some(StaffTagPress::Pick(id))
            }
            Hit::Crowd(k) => {
                if let Some(i) = self.pinned.iter().position(|p| *p == k) {
                    self.pinned.remove(i);
                } else {
                    self.pinned.push(k);
                }
                None
            }
            Hit::Close => {
                self.shut();
                None
            }
            Hit::Row(i) => {
                let (_, rows, _, path) = self.menu.as_mut()?;
                let level = path.iter().fold(&*rows, |l, &k| &l[k].menu);
                let row = level.get(i)?;
                let mut full = path.clone();
                full.push(i);
                if row.menu.is_empty() {
                    self.shut();
                    Some(StaffTagPress::Run(full))
                } else {
                    *path = full;
                    None
                }
            }
        }
    }

    /// `render` and `strokes`: the frame's tags, `more` past the cap, and the lines (`(x0, y0, x1, y1, kind)`, window px).
    pub fn draw(
        &mut self,
        out: &mut Quads,
        font: &Font,
        groups: &[Group],
        more: usize,
        lines: &[(f64, f64, f64, f64, StaffLine)],
        view: (f64, f64),
    ) {
        let mut hits = Vec::new();
        for kind in [StaffLine::Monster, StaffLine::Review] {
            for &(x0, y0, x1, y1, k) in lines {
                if k != kind {
                    continue;
                }
                match k {
                    StaffLine::Monster => {
                        line(out, (x0, y0), (x1, y1), 1.0, MONSTER_LINE);
                        disc(out, (x0, y0), 4.0, HIGH);
                    }
                    StaffLine::Review => {
                        line(out, (x0, y0), (x1, y1), 7.0, [REVIEW[0], REVIEW[1], REVIEW[2], 0.25]);
                        line(out, (x0, y0), (x1, y1), 3.0, REVIEW);
                    }
                }
            }
        }
        for g in groups {
            if !g.x.is_finite() || !g.y.is_finite() || g.members.is_empty() {
                continue;
            }
            if let [m] = g.members.as_slice() {
                let w =
                    text_w(font, &m.name, SIZE).max(if m.line.is_empty() { 0.0 } else { text_w(font, &m.line, SIZE) })
                        + 12.0;
                let h = if m.line.is_empty() { ROW_H } else { ROW_H * 2.0 } + 4.0;
                let r = [(g.x - w / 2.0).round(), (g.y - h).round(), w, h];
                plate(out, r);
                let cx = r[0] + w / 2.0;
                text(out, font, &m.name, cx - text_w(font, &m.name, SIZE) / 2.0, r[1] + 3.0, SIZE, NAME);
                if !m.line.is_empty() {
                    text(
                        out,
                        font,
                        &m.line,
                        cx - text_w(font, &m.line, SIZE) / 2.0,
                        r[1] + 3.0 + ROW_H,
                        SIZE,
                        ink_of(&m.level),
                    );
                }
                hits.push((r, Hit::Pick(m.id.clone())));
                continue;
            }
            let open = self.pinned.contains(&g.key) || self.hover.as_deref() == Some(&g.key);
            let head = format!("{} players here", g.members.len());
            let mut w = text_w(font, &head, SIZE);
            if open {
                for m in &g.members {
                    w = w.max(text_w(font, &m.name, SIZE)).max(text_w(font, &m.line, SIZE));
                }
            }
            w += 12.0;
            let rows: f64 = if open {
                dfo_js::sum(g.members.iter().map(|m| if m.line.is_empty() { 1.0 } else { 2.0 }))
            } else {
                0.0
            };
            let list_h = (rows * ROW_H).min(180.0);
            let h = ROW_H + 4.0 + if open { list_h + 2.0 } else { 0.0 };
            let r = [(g.x - w / 2.0).round(), (g.y - h).round(), w, h];
            plate(out, r);
            text(out, font, &head, r[0] + (w - text_w(font, &head, SIZE)) / 2.0, r[1] + 3.0, SIZE, NAME);
            hits.push((r, Hit::Crowd(g.key.clone())));
            if open {
                let mut y = r[1] + ROW_H + 4.0;
                for m in &g.members {
                    let mh = if m.line.is_empty() { ROW_H } else { ROW_H * 2.0 };
                    if y + mh > r[1] + h {
                        break;
                    }
                    text(out, font, &m.name, r[0] + 6.0, y, SIZE, NAME);
                    if !m.line.is_empty() {
                        text(out, font, &m.line, r[0] + 6.0, y + ROW_H, SIZE, ink_of(&m.level));
                    }
                    hits.push(([r[0], y, w, mh], Hit::Pick(m.id.clone())));
                    y += mh;
                }
            }
        }
        if more > 0 {
            let s = format!("+{more} more players in range");
            let w = text_w(font, &s, SIZE) + 12.0;
            fill(out, [(view.0 - w) / 2.0, 8.0, w, ROW_H + 4.0], PLATE);
            text(out, font, &s, (view.0 - w) / 2.0 + 6.0, 11.0, SIZE, PLAIN);
        }
        if let Some((title, rows, (mx, my), path)) = &self.menu {
            let level = path.iter().fold(rows, |l, &k| &l[k].menu);
            let w =
                level.iter().map(|r| text_w(font, &r.label, SIZE)).fold(text_w(font, title, SIZE), f64::max).max(150.0)
                    + 16.0;
            let h = 8.0 + ROW_H + 4.0 + (level.len() + 1) as f64 * ROW_H;
            let r = [mx.round(), my.round(), w, h];
            fill(out, r, [16.0 / 255.0, 19.0 / 255.0, 23.0 / 255.0, 0.94]);
            border(out, r, 1.0, [EDGE[0], EDGE[1], EDGE[2], 0.45]);
            text(out, font, title, r[0] + 8.0, r[1] + 4.0, SIZE, NAME);
            fill(out, [r[0] + 8.0, r[1] + 4.0 + ROW_H + 1.0, w - 16.0, 1.0], [EDGE[0], EDGE[1], EDGE[2], 0.25]);
            let mut y = r[1] + 8.0 + ROW_H;
            for (i, row) in level.iter().enumerate() {
                text(out, font, &row.label, r[0] + 8.0, y + 1.0, SIZE, NAME);
                hits.push(([r[0], y, w, ROW_H], Hit::Row(i)));
                y += ROW_H;
            }
            text(out, font, "Close", r[0] + 8.0, y + 1.0, SIZE, PLAIN);
            hits.push(([r[0], y, w, ROW_H], Hit::Close));
        }
        self.hits = hits;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_opens_its_level_and_runs_a_leaf() {
        let mut t = StaffTags::default();
        t.open_menu(
            "Ysolda",
            vec![
                MenuRow { label: "Watch".into(), menu: vec![] },
                MenuRow { label: "Mute".into(), menu: vec![MenuRow { label: "1 hour".into(), menu: vec![] }] },
            ],
            Some((10.0, 10.0)),
        );
        t.hits = vec![([0.0, 0.0, 10.0, 10.0], Hit::Row(1))];
        assert_eq!(t.press(5.0, 5.0), None);
        t.hits = vec![([0.0, 0.0, 10.0, 10.0], Hit::Row(0))];
        assert_eq!(t.press(5.0, 5.0), Some(StaffTagPress::Run(vec![1, 0])));
        assert!(t.menu.is_none());
    }
}
