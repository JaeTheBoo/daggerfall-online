//! The classic book reader, ported from `src/ui/bookReader.js` (DaggerfallBookReaderWindow.cs) over a
//! [`dfo_assets::book::BookFile`]: BOOK00I0, the page panel's labels laid out once and scrolled 24 pixels a step,
//! and the next, previous and exit buttons.
//!
//! The reader decides nothing: a press answers a [`BookIntent`] (the sound the JS plays, or close).
//! Departures: a localized `-LOC` book (`layoutLocalizedBookLines`) is not ported, only the classic token stream; the
//! art-less text fallback is not ported (the caller has BOOK00I0 or no reader).

use dfo_assets::book::BookFile;
use dfo_assets::text_rsc::{rsc, TOKEN_TEXT};

use crate::hud::Art;
use crate::native::{draw_backdrop, draw_img, Metrics, BLACK};
use crate::text::{shadow_text, wrap_text, Font, Label};
use crate::Quads;

/// `BOOK_RECTS` (x, y, w, h). previousPage's height 48 is DFU's own.
pub const NEXT_PAGE: [f64; 4] = [208.0, 188.0, 14.0, 8.0];
pub const PREVIOUS_PAGE: [f64; 4] = [181.0, 188.0, 14.0, 48.0];
pub const EXIT: [f64; 4] = [277.0, 187.0, 32.0, 10.0];
/// `PAGE_PANEL`.
pub const PAGE_PANEL: [f64; 4] = [10.0, 21.0, 300.0, 159.0];
pub const SCROLL_AMOUNT: f64 = 24.0;

fn in_rect(r: [f64; 4], x: f64, y: f64) -> bool {
    x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3]
}

/// One layout line: its text, its sticky alignment and its FontPrefix (0 = the host's default font).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookLine {
    pub text: String,
    pub center: bool,
    pub font: i32,
}

/// `layoutBookLines`: one row per text token, pages concatenated, justify and font sticky until an empty line.
pub fn layout_book_lines(book: &BookFile) -> Vec<BookLine> {
    let mut lines = Vec::new();
    let (mut center, mut font, mut tokens) = (false, 0, 0);
    for page in 0..book.page_count as usize {
        for t in book.page_tokens(page).unwrap_or_default() {
            let f = t.formatting;
            if f != rsc::NEW_LINE as i32 {
                tokens += 1;
            }
            if f == TOKEN_TEXT {
                lines.push(BookLine { text: t.text, center, font });
            } else if f == rsc::NEW_LINE as i32 {
                if tokens == 0 {
                    lines.push(BookLine { text: String::new(), center: false, font: 0 });
                    center = false;
                    font = 0;
                }
                tokens = 0;
            } else if f == rsc::JUSTIFY_CENTER as i32 {
                center = true;
            } else if f == rsc::JUSTIFY_LEFT as i32 {
                center = false;
            } else if f == rsc::FONT_PREFIX as i32 {
                font = t.x;
            }
        }
    }
    lines
}

/// A placed label: its wrapped rows, its row pitch, its top (panel-relative, unscrolled) and its height.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedLabel {
    pub center: bool,
    pub font: i32,
    pub rows: Vec<String>,
    pub row_h: f64,
    pub y: f64,
    pub h: f64,
}

/// `placeBookLabels`: each line wraps at the panel width in its own face; the next starts where it ends.
/// `font_for(prefix)` answers the face (FontPrefix 1..5 are FONT0000..FONT0004; anything else the default).
pub fn place_book_labels<'a>(lines: &[BookLine], font_for: &dyn Fn(i32) -> &'a Font) -> (Vec<PlacedLabel>, f64) {
    let mut y = 0.0;
    let placed = lines
        .iter()
        .map(|l| {
            let face = font_for(l.font);
            let row_h = face.fnt.fixed_height as f64;
            let rows =
                if l.text.is_empty() { vec![String::new()] } else { wrap_text(&face.fnt, &l.text, PAGE_PANEL[2]) };
            let h = rows.len() as f64 * row_h;
            let p = PlacedLabel { center: l.center, font: l.font, rows, row_h, y, h };
            y += h;
            p
        })
        .collect();
    (placed, y)
}

/// What a press asks of the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookIntent {
    None,
    /// Play PageTurn: the scroll crossed a page.
    PageTurn,
    /// Play ButtonClick and close the reader.
    Close,
}

/// `BookReaderWindow` over a classic book. The caller plays OpenBook when it opens one.
pub struct BookReader {
    pub lines: Vec<BookLine>,
    pub placed: Vec<PlacedLabel>,
    pub max_height: f64,
    pub scroll: f64,
    pub current_page: i32,
}

impl BookReader {
    /// Lays the book out against the caller's faces, as LayoutBookLabels does once at Setup.
    pub fn new<'a>(lines: Vec<BookLine>, font_for: &dyn Fn(i32) -> &'a Font) -> BookReader {
        let (placed, max_height) = place_book_labels(&lines, font_for);
        BookReader { lines, placed, max_height, scroll: 0.0, current_page: 0 }
    }

    /// `scrollBook`: down stops at the last panel-full, up at zero; crossing a page centre turns the page.
    pub fn scroll_book(&mut self, amount: f64) -> BookIntent {
        if amount < 0.0 && self.scroll - PAGE_PANEL[3] - amount < -self.max_height {
            return BookIntent::None;
        }
        if amount > 0.0 && self.scroll == 0.0 {
            return BookIntent::None;
        }
        self.scroll += amount;
        let centre = (self.scroll / PAGE_PANEL[3] + 0.5).trunc() as i32;
        if centre != self.current_page {
            self.current_page = centre;
            return BookIntent::PageTurn;
        }
        BookIntent::None
    }

    /// `input(code)` with the browser's key codes.
    pub fn key(&mut self, code: &str) -> BookIntent {
        match code {
            "Escape" | "Enter" | "KeyE" => BookIntent::Close,
            "ArrowDown" | "KeyN" => self.scroll_book(-SCROLL_AMOUNT),
            "ArrowUp" | "KeyP" => self.scroll_book(SCROLL_AMOUNT),
            _ => BookIntent::None,
        }
    }

    /// `wheel(dir)`: positive scrolls down the book.
    pub fn wheel(&mut self, dir: f64) -> BookIntent {
        if dir > 0.0 {
            self.scroll_book(-SCROLL_AMOUNT)
        } else if dir < 0.0 {
            self.scroll_book(SCROLL_AMOUNT)
        } else {
            BookIntent::None
        }
    }

    /// `click(vx, vy)` in virtual pixels. Exit wins over the overlapping previous-page rect, as in the JS.
    pub fn click(&mut self, vx: f64, vy: f64) -> BookIntent {
        if in_rect(EXIT, vx, vy) {
            BookIntent::Close
        } else if in_rect(NEXT_PAGE, vx, vy) {
            self.scroll_book(-SCROLL_AMOUNT)
        } else if in_rect(PREVIOUS_PAGE, vx, vy) {
            self.scroll_book(SCROLL_AMOUNT)
        } else {
            BookIntent::None
        }
    }

    /// The page panel's labels and the BOOK00I0 page behind them. A label that overlaps the panel is drawn and cut
    /// to it (the JS's scissor), so a boundary row slides out instead of popping.
    pub fn draw<'a>(
        &self,
        out: &mut Quads,
        art: Art,
        font_for: &dyn Fn(i32) -> &'a Font,
        width: f64,
        height: f64,
        m: Metrics,
    ) {
        draw_backdrop(out, width, height, BLACK);
        draw_img(out, art, m, 0.0, 0.0);
        let mut text = Quads::new();
        for l in &self.placed {
            let pos_y = l.y + self.scroll;
            if !(pos_y < PAGE_PANEL[3] && pos_y + l.h > 0.0) {
                continue;
            }
            let face = font_for(l.font);
            for (r, row) in l.rows.iter().enumerate() {
                if row.is_empty() {
                    continue;
                }
                let y = PAGE_PANEL[1] + pos_y + r as f64 * l.row_h;
                let label = Label { center_in: l.center.then_some(PAGE_PANEL[2]), ..Label::default() };
                shadow_text(&mut text, face, row, m, PAGE_PANEL[0], y, label);
            }
        }
        let clip = [m.ox + PAGE_PANEL[0] * m.s, m.oy + PAGE_PANEL[1] * m.s, PAGE_PANEL[2] * m.s, PAGE_PANEL[3] * m.s];
        out.extend(text.into_iter().filter_map(|q| crate::clip_quad(q, clip)));
    }
}
