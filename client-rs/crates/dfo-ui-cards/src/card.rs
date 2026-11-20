//! The item card's blocks, drawn: the JS builds them as DOM (`.cmp`, `.setbox`, `.sigilbox`, `.worntemp-total`); here
//! a block is a list of [`Line`]s drawn in a box at a virtual-pixel spot. Each line is a key, a run of coloured spans,
//! and optionally a row of pips or a meter under it. The sizes and colours are the Plus sheet's (`.card`, `.cmp`,
//! `.stats`) with one unit for two CSS pixels, so the block matches the JS card at a metrics scale of 2. The sheet's
//! card text has no shadow.

use dfo_ui::native::{draw_rect, Metrics};
use dfo_ui::page::{fit, BAR_BG, TITLE_COLOR};
use dfo_ui::text::{measure_text, shadow_text, Font, Label};
use dfo_ui::Quads;
use dfo_ui_enhanced::sheet::fold_typography;

/// A `.stats` row: 25 CSS px.
pub const LINE_H: f64 = 12.5;
/// The `.cmp` head: its 3 px rule, the head's line and its margin, 27 CSS px down to the first row.
pub const HEAD_H: f64 = 13.5;
pub const PAD: f64 = 3.0;
/// The `dt` column's gap to its `dd` (14 CSS px).
pub const KEY_GAP: f64 = 7.0;
pub const PIP: f64 = 3.0;
/// The `.card` dress: its face and its 1 px border.
pub const CARD_BG: [f64; 4] = rgb(18, 22, 27);
pub const CARD_BORDER: [f64; 4] = rgb(43, 50, 59);
/// The `.card`'s padding (20 CSS px) and border.
pub const CARD_INSET: f64 = 10.5;
const RULE_DARK: [f64; 4] = [5.0 / 255.0, 6.0 / 255.0, 8.0 / 255.0, 0.45];
const RULE_LIGHT: [f64; 4] = [163.0 / 255.0, 152.0 / 255.0, 128.0 / 255.0, 0.16];
const PLAIN: [f64; 4] = rgb(233, 228, 217);
const HEAD: [f64; 4] = rgb(168, 159, 136);
const KEY: [f64; 4] = rgb(185, 178, 161);
const UP: [f64; 4] = rgb(116, 217, 160);
const DOWN: [f64; 4] = rgb(217, 128, 116);
const PIP_EDGE: [f64; 4] = rgb(69, 65, 61);
const PIP_OFF: [f64; 4] = rgb(20, 20, 17);

const fn rgb(r: u8, g: u8, b: u8) -> [f64; 4] {
    [r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0, 1.0]
}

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
            Ink::Plain => PLAIN,
            Ink::Title => HEAD,
            Ink::Dim | Ink::Same => HEAD,
            Ink::Up => UP,
            Ink::Down => DOWN,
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
    /// The `.cmp-head`: a rule above, the words centred in capitals.
    pub head: bool,
}

impl Line {
    pub fn text(t: impl Into<String>, ink: Ink) -> Line {
        Line { spans: vec![(t.into(), ink)], ..Line::default() }
    }

    pub fn head(t: impl Into<String>) -> Line {
        Line { spans: vec![(t.into(), Ink::Title)], head: true, ..Line::default() }
    }

    pub fn pair(key: impl Into<String>, spans: Vec<(String, Ink)>) -> Line {
        Line { key: key.into(), spans, ..Line::default() }
    }

    fn height(&self) -> f64 {
        let mut h = if self.head {
            HEAD_H
        } else if self.key.is_empty() && self.spans.is_empty() {
            0.0
        } else {
            LINE_H
        };
        if !self.pips.is_empty() {
            h += PIP + 4.0;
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
    [x, y, w, dfo_js::sum(lines.iter().map(Line::height)) + PAD * 2.0]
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
    if let Some(c) = edge {
        draw_rect(out, m, r[0], r[1], 1.0, r[3], c);
    }
    let key_w = lines
        .iter()
        .filter(|l| !l.key.is_empty())
        .map(|l| measure_text(&font.fnt, &l.key.to_uppercase()) + KEY_GAP)
        .fold(0.0, f64::max);
    let mut ly = y + PAD;
    for l in lines {
        if l.head {
            draw_rect(out, m, x, ly, w, 1.0, RULE_DARK);
            draw_rect(out, m, x, ly + 1.0, w, 0.5, RULE_LIGHT);
            let t = fit(font, &fold_typography(&l.spans.iter().map(|s| s.0.as_str()).collect::<String>()), w);
            let t = t.to_uppercase();
            let lab = Label { color: HEAD, center_in: Some(w), shadow_offset: 0.0, ..Label::default() };
            shadow_text(out, font, &t, m, x, ly + 5.0, lab);
            ly += HEAD_H;
        } else if !l.key.is_empty() || !l.spans.is_empty() {
            let mut lx = x;
            if !l.key.is_empty() {
                let lab = Label { color: KEY, shadow_offset: 0.0, ..Label::default() };
                shadow_text(out, font, &fit(font, &l.key.to_uppercase(), key_w - KEY_GAP), m, lx, ly, lab);
                lx += key_w;
            }
            for (t, ink) in &l.spans {
                let room = x + w - lx;
                if room <= 0.0 {
                    break;
                }
                let t = fit(font, &fold_typography(t), room);
                let lab = Label { color: ink.color(), shadow_offset: 0.0, ..Label::default() };
                lx += shadow_text(out, font, &t, m, lx, ly, lab) + 3.0;
            }
            ly += LINE_H;
        }
        if !l.pips.is_empty() {
            // the places share the line's width, 2 CSS px apart, each a 1 px frame round its fill
            let n = l.pips.len() as f64;
            let pw = (w - (n - 1.0)) / n;
            for (i, p) in l.pips.iter().enumerate() {
                let px = x + i as f64 * (pw + 1.0);
                draw_rect(out, m, px, ly, pw, PIP, PIP_EDGE);
                let c = if p.on { p.ink.color() } else { PIP_OFF };
                draw_rect(out, m, px + 0.5, ly + 0.5, pw - 1.0, PIP - 1.0, c);
            }
            ly += PIP + 4.0;
        }
        if let Some(f) = l.bar {
            draw_rect(out, m, x, ly, w, 2.0, BAR_BG);
            draw_rect(out, m, x, ly, w * f.clamp(0.0, 1.0), 2.0, TITLE_COLOR);
            ly += 3.0;
        }
    }
    r
}

/// The `.card` the blocks sit on: its face and border round `[x, y, w, h]`.
pub fn card_frame(out: &mut Quads, m: Metrics, r: [f64; 4]) {
    draw_rect(out, m, r[0], r[1], r[2], r[3], CARD_BORDER);
    draw_rect(out, m, r[0] + 0.5, r[1] + 0.5, r[2] - 1.0, r[3] - 1.0, CARD_BG);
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
        assert_eq!(block_rect(0.0, 0.0, 90.0, &lines)[3], LINE_H + PIP + 4.0 + PAD * 2.0);
    }
}
