//! The book, ported from `src/ui/enhanced/enhancedBook.js`: a Daggerfall book read as an open two-page spread over
//! the world, in project-raum's journal colours (`vendor/raum-book`), the rows cut into leaves by row.
//!
//! The classic BookReaderWindow keeps the reading law (its rows, their faces and centring, its exit). This face
//! paginates: `paginate_book` is the JS's own cut, row by row, and the sheet wraps the rows to the leaf first.
//!
//! Departures: the cover flip, the leaf turn and the slide up from below are not animated (the spread is drawn
//! open); the paper's tears, stains and grain are flat parchment with a darker gutter; the pages are set in the
//! FNT faces, not the Cormorant serif (FontPrefix 5, the title cut, is the Title face).

use crate::kit::{Ink, Rect};
use crate::sheet::{Align, Face, Sheet, View};

/// Raum's parchment and inks (`PAPER`), and the cover's board (`BOOK.board`).
pub const PAPER_BASE: [u8; 3] = [216, 201, 168];
pub const PAPER_INK: [u8; 3] = [42, 32, 24];
pub const PAPER_INK_FADED: [u8; 3] = [92, 76, 58];
pub const PAPER_CREASE: [u8; 3] = [172, 154, 122];
pub const BOARD: [u8; 3] = [82, 54, 38];
pub const BOARD_EDGE: [u8; 3] = [116, 82, 56];

fn rgb(c: [u8; 3], a: f64) -> [f64; 4] {
    [c[0] as f64 / 255.0, c[1] as f64 / 255.0, c[2] as f64 / 255.0, a]
}

/// `LEAF_INSET`: Raum's text inset on a leaf.
pub const LEAF_INSET: (f64, f64, f64, f64) = (8.0, 10.0, 20.0, 24.0);

/// `FACE_OF_PREFIX`: FontPrefix 0..5 as a scale and a weight of the one serif.
pub const FACE_OF_PREFIX: [(f64, u32); 6] = [(1.0, 400), (0.9, 400), (0.9, 400), (1.15, 600), (1.0, 400), (1.4, 600)];

/// `bodySize`: about twenty-seven lines a page, never under thirteen CSS pixels.
pub fn body_size(page_h: f64, dpr: f64) -> f64 {
    js_round(page_h / 27.0 / 1.3).max(js_round(13.0 * dpr)).clamp(12.0, 64.0)
}

/// `uiScale`: device pixels per Raum pixel.
pub fn ui_scale(w: f64, h: f64, dpr: f64) -> f64 {
    js_round(w.min(h) * dpr / 300.0).max(1.0)
}

/// `leafSize`: the leaf off the view - tall, at most half the width, never squat.
pub fn leaf_size(ui_w: f64, ui_h: f64) -> (f64, f64) {
    let ph = (ui_h * 0.84).floor().max(60.0);
    let pw = (((ui_w - 16.0) / 2.0).floor() - 8.0).min((ph * 0.72).floor()).max(48.0);
    (pw, ph.min((pw * 1.6).floor()))
}

/// Math.round: halves go up.
fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

/// One label of the placed stream (`placeBookLabels`' output): its wrapped rows, centring, face and row height.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub rows: Vec<String>,
    pub center: bool,
    /// FontPrefix 0..5.
    pub face: u8,
    pub row_h: f64,
    /// A -LOC book's `[/color=]`, 0..1.
    pub color: Option<[f64; 4]>,
}

/// One row on a leaf.
#[derive(Debug, Clone, PartialEq)]
pub struct PageRow {
    pub text: String,
    pub center: bool,
    pub face: u8,
    pub row_h: f64,
    pub y: f64,
    pub color: Option<[f64; 4]>,
}

/// `paginateBook`: the stream cut into leaves `page_h` tall by row; a leaf never opens on a blank row; no rows is
/// one blank leaf.
pub fn paginate_book(placed: &[Placed], page_h: f64) -> Vec<Vec<PageRow>> {
    let mut pages: Vec<Vec<PageRow>> = vec![Vec::new()];
    let mut y = 0.0;
    for label in placed {
        let row_h = label.row_h.trunc().max(1.0);
        for text in &label.rows {
            let page = pages.last().expect("a leaf");
            if y + row_h > page_h && !page.is_empty() {
                pages.push(Vec::new());
                y = 0.0;
            }
            let page = pages.last_mut().expect("a leaf");
            if page.is_empty() && text.is_empty() {
                continue;
            }
            page.push(PageRow {
                text: text.clone(),
                center: label.center,
                face: label.face,
                row_h,
                y,
                color: label.color,
            });
            y += row_h;
        }
    }
    pages
}

/// One line of the book as the classic model holds it (`model.lines`, already converted).
#[derive(Debug, Clone, PartialEq)]
pub struct BookLine {
    pub text: String,
    pub center: bool,
    pub face: u8,
    pub color: Option<[f64; 4]>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BookData {
    pub title: String,
    pub author: String,
    pub lines: Vec<BookLine>,
    /// The left leaf of the open spread (even).
    pub spread: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BookRequest {
    /// Turn a leaf: -1 back, +1 forward (a tap on a page, the wheel, the keys).
    Turn(i32),
    /// Close the book (a tap outside it, Escape, Enter, E): the model's own exit.
    Exit,
}

/// `bookKey`.
pub fn book_key(code: &str) -> Option<BookRequest> {
    match code {
        "Escape" | "Enter" | "KeyE" => Some(BookRequest::Exit),
        "ArrowRight" | "ArrowDown" | "KeyN" | "PageDown" | "Space" => Some(BookRequest::Turn(1)),
        "ArrowLeft" | "ArrowUp" | "KeyP" | "PageUp" => Some(BookRequest::Turn(-1)),
        _ => None,
    }
}

fn face_of(prefix: u8) -> Face {
    if prefix == 5 {
        Face::Title
    } else {
        Face::Body
    }
}

/// The leaf in the view and the pages cut to it.
pub fn layout(v: &View, d: &BookData) -> (Rect, Rect, Vec<Vec<PageRow>>) {
    let (pw, ph) = leaf_size(v.w, v.h);
    let x = (v.w / 2.0).floor();
    let y = ((v.h - ph) / 2.0).floor();
    let left = Rect::new(x - pw, y, pw, ph);
    let right = Rect::new(x, y, pw, ph);
    let margin = 10.0;
    let wrap_w = pw - LEAF_INSET.2 - margin * 2.0;
    let placed: Vec<Placed> = d
        .lines
        .iter()
        .map(|l| {
            let face = face_of(l.face);
            let rows = if l.text.is_empty() { vec![String::new()] } else { v.measure.wrap(face, &l.text, wrap_w) };
            Placed { rows, center: l.center, face: l.face, row_h: v.measure.line_h(face), color: l.color }
        })
        .collect();
    let pages = paginate_book(&placed, ph - LEAF_INSET.3 - margin);
    (left, right, pages)
}

pub fn sheet(v: &View, d: &BookData) -> Sheet<BookRequest> {
    let mut s = Sheet::new();
    s.hit(v.screen(), BookRequest::Exit);
    let (left, right, pages) = layout(v, d);
    // the board behind the leaves and the fore-edge stack
    let board = Rect::new(left.x - 8.0, left.y - 6.0, left.w + right.w + 16.0, left.h + 12.0);
    s.fill(board.shift(4.0, 6.0), [8.0 / 255.0, 6.0 / 255.0, 4.0 / 255.0, 0.45]);
    s.fill(board, rgb(BOARD, 1.0));
    s.fill(Rect::new(board.x, board.y, board.w, 2.0), rgb(BOARD_EDGE, 1.0));
    for (i, leaf) in [left, right].iter().enumerate() {
        s.fill(*leaf, rgb(PAPER_BASE, 1.0));
        let (gx, edge_x) = if i == 0 { (leaf.right() - 10.0, leaf.x) } else { (leaf.x, leaf.right() - 2.0) };
        s.fill(Rect::new(gx, leaf.y, 10.0, leaf.h), rgb(PAPER_CREASE, 0.6));
        s.fill(Rect::new(edge_x, leaf.y, 2.0, leaf.h), rgb(PAPER_CREASE, 1.0));
        let n = d.spread + i;
        let ink_of =
            |c: Option<[f64; 4]>| Ink { color: c.unwrap_or(rgb(PAPER_INK, 1.0)), shadow: None, outline: false };
        let x0 = leaf.x + if i == 0 { LEAF_INSET.0 } else { 12.0 } + 10.0;
        let w = leaf.w - LEAF_INSET.2 - 20.0;
        match pages.get(n) {
            Some(rows) => {
                for r in rows {
                    let y = leaf.y + LEAF_INSET.1 + 5.0 + r.y;
                    let face = face_of(r.face);
                    if r.center {
                        s.text(x0 + w / 2.0, y, r.text.clone(), face, ink_of(r.color), Align::Centre);
                    } else {
                        s.text(x0, y, r.text.clone(), face, ink_of(r.color), Align::Left);
                    }
                }
            }
            None => {
                let faded = Ink { color: rgb(PAPER_INK_FADED, 0.6), shadow: None, outline: false };
                s.text(leaf.x + leaf.w / 2.0, leaf.y + leaf.h / 2.0, "BLANK", Face::Body, faded, Align::Centre);
            }
        }
        let num = Ink { color: rgb(PAPER_INK_FADED, 0.8), shadow: None, outline: false };
        let ny = leaf.bottom() - 11.0 - v.measure.line_h(Face::Small) / 2.0;
        if i == 0 {
            s.text(leaf.x + 8.0, ny, (n + 1).to_string(), Face::Small, num, Align::Left);
        } else {
            s.text(leaf.right() - 8.0, ny, (n + 1).to_string(), Face::Small, num, Align::Right);
        }
        // tap anywhere on a leaf flips: left back, right forward
        s.hit(*leaf, BookRequest::Turn(if i == 0 { -1 } else { 1 }));
    }
    s
}

/// How many spreads the book has at this view (`spreadCount`).
pub fn spreads(v: &View, d: &BookData) -> usize {
    layout(v, d).2.len().div_ceil(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::talk::common::{inside, test_view::views};

    #[test]
    fn pagination_by_row() {
        let lab = |rows: &[&str], h| Placed {
            rows: rows.iter().map(|s| s.to_string()).collect(),
            center: false,
            face: 0,
            row_h: h,
            color: None,
        };
        let pages = paginate_book(&[lab(&["", "a", "b", "c"], 10.0), lab(&["", "d"], 10.0)], 25.0);
        assert_eq!(pages.len(), 3, "the blank row stays on its leaf; d opens the third");
        assert_eq!(pages[0].iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(pages[1][0].text, "c");
        assert_eq!(pages[1][0].y, 0.0);
        assert_eq!(paginate_book(&[], 100.0), vec![Vec::<PageRow>::new()]);
        assert_eq!(leaf_size(960.0, 600.0), (362.0, 504.0));
        assert_eq!(body_size(504.0, 1.0), 14.0);
        assert_eq!(ui_scale(960.0, 600.0, 1.0), 2.0);
    }

    #[test]
    fn leaves_turn_and_outside_exits() {
        let d = BookData {
            title: "The Real Barenziah".into(),
            author: "Anonymous".into(),
            lines: (0..80)
                .map(|i| BookLine { text: format!("Line {i} of the tale."), center: i == 0, face: 4, color: None })
                .collect(),
            spread: 0,
        };
        for v in views() {
            let s = sheet(&v, &d);
            assert!(inside(&v, &s));
            assert_eq!(s.hit_at(2.0, 2.0), Some(BookRequest::Exit));
            assert_eq!(s.hit_at(v.w / 2.0 + 20.0, v.h / 2.0), Some(BookRequest::Turn(1)));
            assert!(spreads(&v, &d) >= 1);
        }
        assert_eq!(book_key("Space"), Some(BookRequest::Turn(1)));
    }
}
