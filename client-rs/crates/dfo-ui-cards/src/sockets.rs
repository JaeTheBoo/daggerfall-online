//! A socketed piece's gem wells and the gem chooser (src/ui/socketWells.js). Which gems an item holds, their lines and
//! names are the loot rules' (dfo-scenerules: socketsOf, gemLine, affixLabel, gemGrade); this file draws the wells
//! and answers presses as [`SocketRequest`]s. Setting or shattering a gem is the server's.

use dfo_ui::native::{draw_rect, Metrics};
use dfo_ui::Quads;

use crate::card::{hex_color, Ink, Line};

pub const WELL: f64 = 15.0;
pub const WELL_GAP: f64 = 4.0;
pub const NO_GEM_TEXT: &str =
    "No gem in your pack to set. Any grade of Ruby, Emerald, Sapphire, Diamond, Jade, Turquoise, Malachite or Amber will do.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grade {
    Chipped,
    Flawed,
    Plain,
    Flawless,
    Perfect,
}

/// `GEM_GRADE_COLOURS`.
pub fn grade_colour(g: Grade) -> [f64; 4] {
    hex_color(
        match g {
            Grade::Chipped => "#7d776c",
            Grade::Flawed => "#b3ab98",
            Grade::Plain => "#e9e4d9",
            Grade::Flawless => "#7fe0ff",
            Grade::Perfect => "#ffd24a",
        },
        [1.0; 4],
    )
}

/// One well: empty, or a gem of a grade with its line's words ("Ruby: +3 Strength").
#[derive(Debug, Clone, PartialEq)]
pub enum Well {
    Empty,
    Gem { grade: Grade, text: String },
}

/// `wellText`, with the shatter warning when it is the well being asked about.
pub fn well_text(w: &Well, asking: bool) -> String {
    match w {
        Well::Empty => "Empty socket".into(),
        Well::Gem { text, .. } if asking => format!("{text}. Click again to shatter it"),
        Well::Gem { text, .. } => text.clone(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocketRequest {
    /// A well pressed: an empty one opens the chooser, a set one asks, and asked again shatters (the caller's flow).
    Well(usize),
    /// A gem picked from the chooser, by its id.
    Set(String),
}

/// The wells' boxes, centred in `w` at `y`.
pub fn wells_layout(n: usize, x: f64, y: f64, w: f64) -> Vec<[f64; 4]> {
    let total = n as f64 * WELL + n.saturating_sub(1) as f64 * WELL_GAP;
    let x0 = x + (w - total) / 2.0;
    (0..n).map(|i| [x0 + i as f64 * (WELL + WELL_GAP), y, WELL, WELL]).collect()
}

/// `socketWells`: the dark wells, a set one ringed in its grade's colour; `asking` rings red, `open` gold.
pub fn draw_wells(
    out: &mut Quads,
    m: Metrics,
    wells: &[Well],
    boxes: &[[f64; 4]],
    asking: Option<usize>,
    open: Option<usize>,
) {
    for (i, (w, b)) in wells.iter().zip(boxes).enumerate() {
        let ring = match w {
            Well::Gem { .. } if asking == Some(i) => [0.82, 0.38, 0.31, 1.0],
            Well::Gem { grade, .. } => grade_colour(*grade),
            Well::Empty if open == Some(i) => [0.95, 0.81, 0.53, 1.0],
            Well::Empty => [0.42, 0.38, 0.33, 1.0],
        };
        draw_rect(out, m, b[0], b[1], b[2], b[3], ring);
        draw_rect(out, m, b[0] + 1.0, b[1] + 1.0, b[2] - 2.0, b[3] - 2.0, [0.02, 0.02, 0.03, 1.0]);
        if let Well::Gem { grade, .. } = w {
            let c = grade_colour(*grade);
            draw_rect(out, m, b[0] + 4.0, b[1] + 4.0, b[2] - 8.0, b[3] - 8.0, c);
        }
    }
}

/// A press on the wells.
pub fn wells_hit(boxes: &[[f64; 4]], vx: f64, vy: f64) -> Option<SocketRequest> {
    boxes.iter().position(|b| vx >= b[0] && vy >= b[1] && vx < b[0] + b[2] && vy < b[1] + b[3]).map(SocketRequest::Well)
}

/// A gem the chooser offers: id, name, grade, how many are in the pack, and the line it would give this piece.
#[derive(Debug, Clone, PartialEq)]
pub struct GemChoice {
    pub id: String,
    pub name: String,
    pub grade: Grade,
    pub count: u32,
    pub line: String,
}

/// `socketChooser`: a row a gem, or the note that the pack holds none.
pub fn chooser_lines(choices: &[GemChoice]) -> Vec<Line> {
    if choices.is_empty() {
        return vec![Line::text(NO_GEM_TEXT, Ink::Dim)];
    }
    choices
        .iter()
        .map(|c| {
            let name = if c.count > 1 { format!("{} ({})", c.name, c.count) } else { c.name.clone() };
            Line {
                spans: vec![(name, Ink::Rgb(grade_colour(c.grade))), (c.line.clone(), Ink::Plain)],
                ..Line::default()
            }
        })
        .collect()
}

/// `markSocketFrame`'s pips on an item tile: one a socket, lit in its gem's grade.
pub fn draw_tile_pips(out: &mut Quads, m: Metrics, wells: &[Well], tile: [f64; 4]) {
    let n = wells.len() as f64;
    let x0 = tile[0] + (tile[2] - (n * 3.0 - 1.0)) / 2.0;
    for (i, w) in wells.iter().enumerate() {
        let c = match w {
            Well::Empty => [0.02, 0.02, 0.03, 1.0],
            Well::Gem { grade, .. } => grade_colour(*grade),
        };
        draw_rect(out, m, x0 + i as f64 * 3.0, tile[1] + 1.0, 2.0, 2.0, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wells_centre_and_hit() {
        let b = wells_layout(2, 0.0, 10.0, 100.0);
        assert_eq!(b[0], [33.0, 10.0, WELL, WELL]);
        assert_eq!(wells_hit(&b, 53.0, 12.0), Some(SocketRequest::Well(1)));
        let g = Well::Gem { grade: Grade::Plain, text: "Ruby: +3 Strength".into() };
        assert_eq!(well_text(&g, true), "Ruby: +3 Strength. Click again to shatter it");
        assert_eq!(chooser_lines(&[])[0].spans[0].0, NO_GEM_TEXT);
    }
}
