//! The few drawing steps the crate's DOM faces share: a solid box, a CSS border, a horizontal gradient and a
//! shadowed web-font line, all as dfo-ui quads.

use dfo_ui::{Quad, Quads, FULL_UV};
use dfo_ui_enhanced::webfont::WebFace;

pub type Rgba = [f64; 4];

/// A solid rectangle.
pub fn fill(out: &mut Quads, x: f64, y: f64, w: f64, h: f64, color: Rgba) {
    if w > 0.0 && h > 0.0 && color[3] > 0.0 {
        out.push(Quad { tex: None, x, y, w, h, uv: FULL_UV, color });
    }
}

/// A box with a border of `b` pixels inside its rect (CSS `box-sizing: border-box`).
pub fn bordered(out: &mut Quads, r: [f64; 4], bg: Rgba, border: Rgba, b: f64) {
    let [x, y, w, h] = r;
    fill(out, x, y, w, h, bg);
    fill(out, x, y, w, b, border);
    fill(out, x, y + h - b, w, b, border);
    fill(out, x, y + b, b, h - 2.0 * b, border);
    fill(out, x + w - b, y + b, b, h - 2.0 * b, border);
}

/// A left-to-right gradient through `stops` (`(at 0..1, colour)`), as one-pixel-wide strips.
pub fn hgradient(out: &mut Quads, r: [f64; 4], stops: &[(f64, Rgba)]) {
    let [x, y, w, h] = r;
    let n = w.ceil().max(1.0) as usize;
    for i in 0..n {
        let t = (i as f64 + 0.5) / n as f64;
        out.push(Quad {
            tex: None,
            x: x + i as f64,
            y,
            w: 1.0f64.min(w - i as f64),
            h,
            uv: FULL_UV,
            color: at(stops, t),
        });
    }
}

fn at(stops: &[(f64, Rgba)], t: f64) -> Rgba {
    let Some(first) = stops.first() else { return [0.0; 4] };
    if t <= first.0 {
        return first.1;
    }
    for w in stops.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if t <= b {
            let k = if b > a { (t - a) / (b - a) } else { 1.0 };
            return [0, 1, 2, 3].map(|i| ca[i] + (cb[i] - ca[i]) * k);
        }
    }
    stops[stops.len() - 1].1
}

/// One line of web-font text with the plaque's `2px 2px 0` shadow (the line box's top-left at `x, y`).
pub fn shadow_line(out: &mut Quads, face: &WebFace, text: &str, x: f64, y: f64, color: Rgba, shadow: Rgba) {
    face.draw(out, text, x + 2.0, y + 2.0, shadow);
    face.draw(out, text, x, y, color);
}

/// `text` cut with an ellipsis to fit `w` pixels in `face`.
pub fn fit(face: &WebFace, text: &str, w: f64) -> String {
    if face.width(text) <= w {
        return text.to_string();
    }
    let mut s: String = text.to_string();
    while !s.is_empty() && face.width(&format!("{s}...")) > w {
        s.pop();
    }
    format!("{}...", s.trim_end())
}

/// `text` broken at spaces into lines no wider than `w` in `face` (a word wider than `w` stands alone).
pub fn wrap(face: &WebFace, text: &str, w: f64) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let next = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if face.width(&next) <= w || cur.is_empty() {
            cur = next;
        } else {
            lines.push(std::mem::replace(&mut cur, word.to_string()));
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// A whole number with the en-US thousands commas (`toLocaleString('en-US')`).
pub fn thousands(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// `#rrggbb` (or `#rgb`) with alpha.
pub fn hex(css: &str, a: f64) -> Rgba {
    let mut c = dfo_ui_enhanced::tones::c(css);
    c[3] = a;
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradient_stops_interpolate_and_clamp() {
        let s = [(0.0, [0.0, 0.0, 0.0, 1.0]), (0.5, [1.0, 1.0, 1.0, 1.0])];
        assert_eq!(at(&s, 0.25), [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(at(&s, 0.9), [1.0, 1.0, 1.0, 1.0]);
        let mut q = Quads::new();
        hgradient(&mut q, [0.0, 0.0, 10.0, 4.0], &s);
        assert_eq!(q.len(), 10);
        bordered(&mut q, [0.0, 0.0, 10.0, 10.0], [0.0; 4], [1.0; 4], 2.0);
        assert_eq!(q.len(), 14, "a clear background draws nothing, the four sides do");
        assert_eq!(
            (thousands(1234567), thousands(-999), thousands(1000)),
            ("1,234,567".into(), "-999".into(), "1,000".into())
        );
    }
}
