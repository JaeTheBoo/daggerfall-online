//! The item card's blocks, drawn: the JS builds them as DOM (`.cmp`, `.setbox`, `.sigilbox`, `.worntemp-total`); here
//! a block is a list of [`Line`]s drawn in a box at a virtual-pixel spot. Each line is a key, a run of coloured spans,
//! and optionally a row of pips or a meter under it.

use dfo_ui::native::{draw_rect, Metrics, DEFAULT_TEXT_COLOR};
use dfo_ui::page::{fit, BAD_COLOR, BAR_BG, DIM_COLOR, GOOD_COLOR, TITLE_COLOR};
use dfo_ui::text::{measure_text, shadow_text, Font, Label};
use dfo_ui::Quads;
use dfo_ui_enhanced::sheet::fold_typography;

pub const LINE_H: f64 = 9.0;
pub const PAD: f64 = 3.0;
pub const KEY_W: f64 = 52.0;
pub const PIP: f64 = 4.0;
pub const CARD_BG: [f64; 4] = [0.06, 0.05, 0.03, 0.88];

/// A span's colour: `Up` is the wear's green, `Down` its red (every number here is better higher).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Ink {
    #[default]
    Plain,
    Title,
    Dim,
    Up,
    Down,
    Same,
    /// A set's or a gem's own colour.
    Rgb([f64; 4]),
}

impl Ink {
    pub fn color(self) -> [f64; 4] {
        match self {
            Ink::Plain => DEFAULT_TEXT_COLOR,
            Ink::Title => TITLE_COLOR,
            Ink::Dim | Ink::Same => DIM_COLOR,
            Ink::Up => GOOD_COLOR,
            Ink::Down => BAD_COLOR,
            Ink::Rgb(c) => c,
        }
    }

    /// The tone of a signed difference.
    pub fn of(d: f64) -> Ink {
        if d > 0.0 {
            Ink::Up
        } else if d < 0.0 {
            Ink::Down
        } else {
            Ink::Same
        }
    }
}

/// One pip of a row: lit, and its colour when lit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pip {
    pub on: bool,
    pub ink: Ink,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Line {
    /// The key column (a `dt`); empty runs the spans from the left edge.
    pub key: String,
    pub spans: Vec<(String, Ink)>,
    pub pips: Vec<Pip>,
    /// A meter under the line, `0..=1`.
    pub bar: Option<f64>,
}

impl Line {
    pub fn text(t: impl Into<String>, ink: Ink) -> Line {
        Line { spans: vec![(t.into(), ink)], ..Line::default() }
    }

    pub fn pair(key: impl Into<String>, spans: Vec<(String, Ink)>) -> Line {
        Line { key: key.into(), spans, ..Line::default() }
    }

    fn height(&self) -> f64 {
        let mut h = if self.key.is_empty() && self.spans.is_empty() { 0.0 } else { LINE_H };
        if !self.pips.is_empty() {
            h += PIP + 2.0;
        }
        if self.bar.is_some() {
            h += 3.0;
        }
        h
    }
}

/// `tenth`: to the tenth, halves up (JS `Math.round`).
pub fn tenth(x: f64) -> f64 {
    (x * 10.0 + 0.5).floor() / 10.0
}

/// `delta`: a signed difference in its tone ("+3", "-1.5", "±0").
pub fn delta(d: f64, digits: usize) -> (String, Ink) {
    let r = if digits > 0 { tenth(d) } else { d };
    let sign = if r > 0.0 {
        "+"
    } else if r < 0.0 {
        "-"
    } else {
        "\u{b1}"
    };
    (format!("{sign}{:.*}", digits, r.abs()), Ink::of(r))
}

/// The block's box at `(x, y)`, `w` wide.
pub fn block_rect(x: f64, y: f64, w: f64, lines: &[Line]) -> [f64; 4] {
    [x, y, w, lines.iter().map(Line::height).sum::<f64>() + PAD * 2.0]
}

/// Draws a block; answers its box.
#[allow(clippy::too_many_arguments)]
pub fn draw_block(
    out: &mut Quads,
    m: Metrics,
    font: &Font,
    x: f64,
    y: f64,
    w: f64,
    lines: &[Line],
    edge: Option<[f64; 4]>,
) -> [f64; 4] {
    let r = block_rect(x, y, w, lines);
    draw_rect(out, m, r[0], r[1], r[2], r[3], CARD_BG);
    if let Some(c) = edge {
        draw_rect(out, m, r[0], r[1], 1.0, r[3], c);
    }
    let mut ly = y + PAD;
    for l in lines {
        if !l.key.is_empty() || !l.spans.is_empty() {
            let mut lx = x + PAD;
            if !l.key.is_empty() {
                let lab = Label { color: DIM_COLOR, ..Label::default() };
                shadow_text(out, font, &fit(font, &l.key, KEY_W - 2.0), m, lx, ly, lab);
                lx += KEY_W;
            }
            for (t, ink) in &l.spans {
                let room = x + w - PAD - lx;
                if room <= 0.0 {
                    break;
                }
                let t = fit(font, &fold_typography(t), room);
                let lab = Label { color: ink.color(), ..Label::default() };
                lx += shadow_text(out, font, &t, m, lx, ly, lab) + measure_text(&font.fnt, " ");
            }
            ly += LINE_H;
        }
        if !l.pips.is_empty() {
            for (i, p) in l.pips.iter().enumerate() {
                let px = x + PAD + i as f64 * (PIP + 2.0);
                let c = if p.on { p.ink.color() } else { BAR_BG };
                draw_rect(out, m, px, ly, PIP, PIP, c);
            }
            ly += PIP + 2.0;
        }
        if let Some(f) = l.bar {
            draw_rect(out, m, x + PAD, ly, w - PAD * 2.0, 2.0, BAR_BG);
            draw_rect(out, m, x + PAD, ly, (w - PAD * 2.0) * f.clamp(0.0, 1.0), 2.0, TITLE_COLOR);
            ly += 3.0;
        }
    }
    r
}

/// `toLocaleString('en-US')` for a whole number: 7420 is "7,420".
pub fn thousands(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut out = String::from(if n < 0 { "-" } else { "" });
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `#rrggbb` as a colour, else `fallback`.
pub fn hex_color(hex: &str, fallback: [f64; 4]) -> [f64; 4] {
    let h = hex.strip_prefix('#').unwrap_or("");
    if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return fallback;
    }
    let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64 / 255.0;
    [p(0), p(2), p(4), 1.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deltas_and_colours() {
        assert_eq!(delta(3.0, 0), ("+3".into(), Ink::Up));
        assert_eq!(delta(-0.04, 1), ("\u{b1}0.0".into(), Ink::Same));
        assert_eq!(delta(-1.25, 1), ("-1.2".into(), Ink::Down));
        assert_eq!(hex_color("#ff0000", [0.0; 4]), [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(hex_color("red", [0.5; 4]), [0.5; 4]);
        let lines =
            [Line::text("a", Ink::Plain), Line { pips: vec![Pip { on: true, ink: Ink::Up }], ..Line::default() }];
        assert_eq!(block_rect(0.0, 0.0, 90.0, &lines)[3], LINE_H + PIP + 2.0 + PAD * 2.0);
    }
}
