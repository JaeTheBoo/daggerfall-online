//! A classic-drawn page kit for the screens the JS draws as DOM panels (the guild window's pages, the settings
//! screen, the level-up window): a dark panel on DFU's 320x200 screen with a title bar, a rail of tabs on the left,
//! a scrolled column of rows (a label and its cells: text, buttons, toggles, steppers) and a foot line.
//!
//! The kit draws and hit-tests only. Each screen module builds a [`PageView`] from its state each frame and turns a
//! [`PageHit`] into its own intent. Fonts are the classic bitmap fonts at their own size, so a row is 10 pixels.

use crate::menu::in_rect;
use crate::native::{draw_backdrop, draw_rect, native_metrics, Metrics, DEFAULT_TEXT_COLOR};
use crate::text::{measure_text, shadow_text, Font, Label};
use crate::{clip_quad, Quads};

pub const PANEL_BG: [f64; 4] = [0.08, 0.06, 0.04, 0.96];
pub const BAR_BG: [f64; 4] = [0.16, 0.11, 0.06, 1.0];
pub const CELL_BG: [f64; 4] = [0.22, 0.16, 0.09, 1.0];
pub const CELL_OFF_BG: [f64; 4] = [0.12, 0.10, 0.08, 1.0];
pub const SELECTED_BG: [f64; 4] = [0.36, 0.24, 0.10, 1.0];
pub const TITLE_COLOR: [f64; 4] = [0.95, 0.80, 0.45, 1.0];
pub const DIM_COLOR: [f64; 4] = [0.62, 0.58, 0.50, 1.0];
/// A disabled button's word (src/ui/enhanced/enhancedStyle.js `[disabled]`: #4a463d), well apart from a dim note.
pub const OFF_TEXT_COLOR: [f64; 4] = [0x4a as f64 / 255.0, 0x46 as f64 / 255.0, 0x3d as f64 / 255.0, 1.0];
pub const GOOD_COLOR: [f64; 4] = [0.45, 0.85, 0.45, 1.0];
pub const BAD_COLOR: [f64; 4] = [0.95, 0.40, 0.35, 1.0];

/// The page's regions, virtual pixels.
pub const TITLE_BAR: [f64; 4] = [0.0, 0.0, 320.0, 13.0];
pub const CLOSE: [f64; 4] = [304.0, 2.0, 14.0, 9.0];
pub const RAIL: [f64; 4] = [2.0, 15.0, 72.0, 170.0];
pub const CONTENT: [f64; 4] = [78.0, 15.0, 240.0, 170.0];
pub const FOOT: [f64; 4] = [0.0, 187.0, 320.0, 13.0];
pub const ROW_H: f64 = 10.0;
pub const TAB_H: f64 = 11.0;
/// A cell's size; a row's cells stand right-aligned.
pub const CELL_W: f64 = 56.0;
pub const CELL_GAP: f64 = 2.0;

/// A row's tone: a section title, a plain row, a note or a coloured state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Plain,
    Title,
    Note,
    Dim,
    Good,
    Bad,
}

impl Tone {
    fn color(self) -> [f64; 4] {
        match self {
            Tone::Plain => DEFAULT_TEXT_COLOR,
            Tone::Title => TITLE_COLOR,
            Tone::Note | Tone::Dim => DIM_COLOR,
            Tone::Good => GOOD_COLOR,
            Tone::Bad => BAD_COLOR,
        }
    }
}

/// One control at a row's right.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// Text that answers nothing.
    Text(String),
    /// A button; a disabled one draws dim and answers nothing.
    Button { label: String, enabled: bool },
    /// A tick box.
    Toggle(bool),
    /// A value with `<` and `>` halves (a slider or a list of choices).
    Step(String),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Row {
    pub label: String,
    pub tone: Tone,
    pub cells: Vec<Cell>,
    /// The row is the page's selection (drawn on a lit band).
    pub selected: bool,
}

impl Row {
    pub fn title(label: impl Into<String>) -> Row {
        Row { label: label.into(), tone: Tone::Title, ..Row::default() }
    }

    pub fn note(label: impl Into<String>) -> Row {
        Row { label: label.into(), tone: Tone::Note, ..Row::default() }
    }

    pub fn plain(label: impl Into<String>, cells: Vec<Cell>) -> Row {
        Row { label: label.into(), cells, ..Row::default() }
    }
}

/// One frame of a page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PageView {
    pub title: String,
    pub tabs: Vec<String>,
    pub tab: usize,
    pub rows: Vec<Row>,
    /// The foot line: help, a refusal, the pool left.
    pub foot: String,
}

/// What a press landed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageHit {
    Close,
    Tab(usize),
    /// A row's label.
    Row(usize),
    /// A row's cell; `dir` is -1 or +1 on a stepper's halves, 0 elsewhere.
    Cell {
        row: usize,
        cell: usize,
        dir: i32,
    },
    /// The scroll moved.
    Scrolled,
}

/// The rows the content shows at once.
pub const VISIBLE_ROWS: usize = (CONTENT[3] / ROW_H) as usize;

/// The kit's own state: the content's scroll.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Page {
    pub scroll: usize,
}

/// A row's cell `cell` of `cells`, right-aligned in the content (virtual pixels).
pub fn cell_rect(row_y: f64, cell: usize, cells: usize) -> [f64; 4] {
    let right = CONTENT[0] + CONTENT[2] - 2.0;
    let x = right - (cells - cell) as f64 * (CELL_W + CELL_GAP) + CELL_GAP;
    [x, row_y + 1.0, CELL_W, ROW_H - 2.0]
}

impl Page {
    fn clamp(&mut self, rows: usize) {
        self.scroll = self.scroll.min(rows.saturating_sub(VISIBLE_ROWS));
    }

    /// Scroll by `dir` rows (the wheel, or PageUp/PageDown by a page).
    pub fn scroll_by(&mut self, v: &PageView, dir: i32) {
        self.scroll = (self.scroll as i64 + dir as i64).max(0) as usize;
        self.clamp(v.rows.len());
    }

    /// A key the kit handles itself: the arrows and the page keys scroll.
    pub fn key(&mut self, v: &PageView, code: &str) -> Option<PageHit> {
        let d = match code {
            "ArrowUp" => -1,
            "ArrowDown" => 1,
            "PageUp" => -(VISIBLE_ROWS as i32),
            "PageDown" => VISIBLE_ROWS as i32,
            _ => return None,
        };
        self.scroll_by(v, d);
        Some(PageHit::Scrolled)
    }

    /// The thing under virtual `(vx, vy)`.
    pub fn hit(&mut self, v: &PageView, vx: f64, vy: f64) -> Option<PageHit> {
        self.clamp(v.rows.len());
        if in_rect(CLOSE, vx, vy) {
            return Some(PageHit::Close);
        }
        if !v.tabs.is_empty() && in_rect(RAIL, vx, vy) {
            let i = ((vy - RAIL[1]) / TAB_H).floor() as usize;
            return (i < v.tabs.len()).then_some(PageHit::Tab(i));
        }
        if !in_rect(content_rect(v), vx, vy) {
            return None;
        }
        let r = self.scroll + ((vy - CONTENT[1]) / ROW_H).floor() as usize;
        let row = v.rows.get(r)?;
        let y = CONTENT[1] + (r - self.scroll) as f64 * ROW_H;
        for (c, cell) in row.cells.iter().enumerate() {
            let cr = cell_rect(y, c, row.cells.len());
            if !in_rect(cr, vx, vy) {
                continue;
            }
            return match cell {
                Cell::Text(_) | Cell::Button { enabled: false, .. } => None,
                Cell::Step(_) => {
                    Some(PageHit::Cell { row: r, cell: c, dir: if vx < cr[0] + cr[2] / 2.0 { -1 } else { 1 } })
                }
                _ => Some(PageHit::Cell { row: r, cell: c, dir: 0 }),
            };
        }
        Some(PageHit::Row(r))
    }

    pub fn draw(&mut self, out: &mut Quads, v: &PageView, width: f64, height: f64, font: &Font) -> Metrics {
        self.clamp(v.rows.len());
        let m = native_metrics(width, height);
        draw_backdrop(out, width, height, [0.0, 0.0, 0.0, 0.5]);
        draw_rect(out, m, 0.0, 0.0, 320.0, 200.0, PANEL_BG);
        let [tx, ty, tw, th] = TITLE_BAR;
        draw_rect(out, m, tx, ty, tw, th, BAR_BG);
        let title = Label { center_in: Some(tw), color: TITLE_COLOR, ..Label::default() };
        shadow_text(out, font, &v.title, m, tx, ty + 3.0, title);
        shadow_text(out, font, "X", m, CLOSE[0] + 4.0, CLOSE[1] + 1.0, Label::default());
        for (i, t) in v.tabs.iter().enumerate() {
            let y = RAIL[1] + i as f64 * TAB_H;
            draw_rect(out, m, RAIL[0], y, RAIL[2], TAB_H - 1.0, if i == v.tab { SELECTED_BG } else { BAR_BG });
            let l = Label { color: if i == v.tab { TITLE_COLOR } else { DEFAULT_TEXT_COLOR }, ..Label::default() };
            shadow_text(out, font, &fit(font, t, RAIL[2] - 4.0), m, RAIL[0] + 2.0, y + 2.0, l);
        }
        let area = content_rect(v);
        let clip = [m.ox + area[0] * m.s, m.oy + area[1] * m.s, area[2] * m.s, area[3] * m.s];
        let mut quads = Quads::new();
        for (i, row) in v.rows.iter().enumerate().skip(self.scroll).take(VISIBLE_ROWS) {
            let y = area[1] + (i - self.scroll) as f64 * ROW_H;
            if row.selected {
                draw_rect(&mut quads, m, area[0], y, area[2], ROW_H, SELECTED_BG);
            }
            let lx = area[0] + if row.tone == Tone::Title { 0.0 } else { 4.0 };
            let end = if row.cells.is_empty() { area[0] + area[2] } else { cell_rect(y, 0, row.cells.len())[0] };
            let label_w = end - lx - 4.0;
            let l = Label { color: row.tone.color(), ..Label::default() };
            shadow_text(&mut quads, font, &fit(font, &row.label, label_w), m, lx, y + 2.0, l);
            for (c, cell) in row.cells.iter().enumerate() {
                draw_cell(&mut quads, m, font, cell_rect(y, c, row.cells.len()), cell);
            }
        }
        out.extend(quads.into_iter().filter_map(|q| clip_quad(q, clip)));
        if v.rows.len() > VISIBLE_ROWS {
            let (bar_h, n) = (area[3], v.rows.len() as f64);
            let h = (bar_h * VISIBLE_ROWS as f64 / n).max(6.0);
            let y = area[1] + (bar_h - h) * self.scroll as f64 / (n - VISIBLE_ROWS as f64);
            draw_rect(out, m, area[0] + area[2] + 1.0, y, 1.0, h, TITLE_COLOR);
        }
        let [fx, fy, fw, fh] = FOOT;
        draw_rect(out, m, fx, fy, fw, fh, BAR_BG);
        shadow_text(out, font, &fit(font, &v.foot, fw - 8.0), m, fx + 4.0, fy + 3.0, Label::default());
        m
    }
}

/// The content without the rail when the page has no tabs.
fn content_rect(v: &PageView) -> [f64; 4] {
    if v.tabs.is_empty() {
        [RAIL[0] + 2.0, CONTENT[1], CONTENT[0] + CONTENT[2] - RAIL[0] - 2.0, CONTENT[3]]
    } else {
        CONTENT
    }
}

/// A label cut to `w` pixels with "..." where it does not fit.
pub fn fit(font: &Font, text: &str, w: f64) -> String {
    if measure_text(&font.fnt, text) <= w {
        return text.into();
    }
    let mut s: String = text.into();
    while !s.is_empty() && measure_text(&font.fnt, &format!("{s}...")) > w {
        s.pop();
    }
    format!("{}...", s.trim_end())
}

fn draw_cell(out: &mut Quads, m: Metrics, font: &Font, r: [f64; 4], cell: &Cell) {
    let centred = |out: &mut Quads, text: &str, color| {
        let l = Label { center_in: Some(r[2]), color, ..Label::default() };
        shadow_text(out, font, &fit(font, text, r[2] - 2.0), m, r[0], r[1] + 1.0, l);
    };
    match cell {
        Cell::Text(t) => {
            let l = Label { color: DIM_COLOR, ..Label::default() };
            let t = fit(font, t, r[2]);
            shadow_text(out, font, &t, m, r[0] + r[2] - measure_text(&font.fnt, &t), r[1] + 1.0, l);
        }
        Cell::Button { label, enabled } => {
            draw_rect(out, m, r[0], r[1], r[2], r[3], if *enabled { CELL_BG } else { CELL_OFF_BG });
            centred(out, label, if *enabled { DEFAULT_TEXT_COLOR } else { OFF_TEXT_COLOR });
        }
        Cell::Toggle(on) => {
            let b = [r[0] + r[2] - r[3], r[1], r[3], r[3]];
            draw_rect(out, m, b[0], b[1], b[2], b[3], CELL_BG);
            if *on {
                draw_rect(out, m, b[0] + 2.0, b[1] + 2.0, b[2] - 4.0, b[3] - 4.0, TITLE_COLOR);
            }
        }
        Cell::Step(value) => {
            draw_rect(out, m, r[0], r[1], r[2], r[3], CELL_BG);
            shadow_text(out, font, "<", m, r[0] + 1.0, r[1] + 1.0, Label::default());
            shadow_text(out, font, ">", m, r[0] + r[2] - 5.0, r[1] + 1.0, Label::default());
            let l = Label { center_in: Some(r[2] - 12.0), ..Label::default() };
            shadow_text(out, font, &fit(font, value, r[2] - 14.0), m, r[0] + 6.0, r[1] + 1.0, l);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(rows: usize) -> PageView {
        let mut v = PageView { title: "T".into(), tabs: vec!["A".into(), "B".into()], ..PageView::default() };
        v.rows.push(Row::title("Section"));
        v.rows.push(Row::plain("Step", vec![Cell::Step("4".into())]));
        v.rows.push(Row::plain("Buy", vec![Cell::Button { label: "Buy".into(), enabled: false }, Cell::Toggle(true)]));
        v.rows.extend((3..rows).map(|i| Row::plain(format!("r{i}"), vec![])));
        v
    }

    #[test]
    fn hits_tabs_rows_and_cells() {
        let v = view(40);
        let mut p = Page::default();
        assert_eq!(p.hit(&v, 310.0, 5.0), Some(PageHit::Close));
        assert_eq!(p.hit(&v, 10.0, 15.0 + 11.0 + 1.0), Some(PageHit::Tab(1)));
        assert_eq!(p.hit(&v, 10.0, 15.0 + 33.0), None);
        let r = cell_rect(25.0, 0, 1);
        assert_eq!(p.hit(&v, r[0] + 1.0, 27.0), Some(PageHit::Cell { row: 1, cell: 0, dir: -1 }));
        assert_eq!(p.hit(&v, r[0] + r[2] - 1.0, 27.0), Some(PageHit::Cell { row: 1, cell: 0, dir: 1 }));
        let (b, t) = (cell_rect(35.0, 0, 2), cell_rect(35.0, 1, 2));
        assert_eq!(p.hit(&v, b[0] + 1.0, 37.0), None); // the disabled button
        assert_eq!(p.hit(&v, t[0] + 1.0, 37.0), Some(PageHit::Cell { row: 2, cell: 1, dir: 0 }));
        assert_eq!(p.hit(&v, 90.0, 37.0), Some(PageHit::Row(2)));
        assert_eq!(p.key(&v, "PageDown"), Some(PageHit::Scrolled));
        assert_eq!(p.scroll, VISIBLE_ROWS);
        p.scroll_by(&v, 100);
        assert_eq!(p.scroll, 40 - VISIBLE_ROWS);
        assert_eq!(p.hit(&v, 90.0, 16.0), Some(PageHit::Row(40 - VISIBLE_ROWS)));
    }
}
