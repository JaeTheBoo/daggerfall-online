//! fillText for the recorded canvas: a CSS font string read for its size, weight and slant, the words laid out with
//! the face's advances and kerning, and each glyph's outline handed back as a path in user space (so the replay fills
//! it under the canvas's transform, clip and colour). The faces are Liberation Serif, vendored in `fonts/` (the JS
//! asks for Georgia; see fonts/README.md).

use std::sync::OnceLock;

use ab_glyph::{Font, FontRef, OutlineCurve};
use tiny_skia::{Path, PathBuilder};

const REGULAR: &[u8] = include_bytes!("../../fonts/LiberationSerif-Regular.ttf");
const BOLD: &[u8] = include_bytes!("../../fonts/LiberationSerif-Bold.ttf");
const ITALIC: &[u8] = include_bytes!("../../fonts/LiberationSerif-Italic.ttf");

/// The face a CSS font names: bold, italic or regular (no painter asks for bold italic; bold stands in for it).
fn face(font: &str) -> &'static FontRef<'static> {
    static FACES: OnceLock<[FontRef<'static>; 3]> = OnceLock::new();
    let faces = FACES.get_or_init(|| {
        [REGULAR, BOLD, ITALIC].map(|b| FontRef::try_from_slice(b).expect("vendored Liberation Serif"))
    });
    let has = |w: &str| font.split_whitespace().any(|t| t == w);
    if has("bold") || has("700") {
        &faces[1]
    } else if has("italic") {
        &faces[2]
    } else {
        &faces[0]
    }
}

/// px per font unit.
fn scale(f: &FontRef, px: f64) -> f64 {
    px / f64::from(f.units_per_em().unwrap_or(2048.0))
}

/// measureText(text).width in `font`, with the vendored face's advances and kerning.
pub fn measure(font: &str, text: &str) -> f64 {
    let f = face(font);
    let mut w = 0.0;
    let mut prev = None;
    for ch in text.chars() {
        let id = f.glyph_id(ch);
        if let Some(p) = prev {
            w += f64::from(f.kern_unscaled(p, id));
        }
        w += f64::from(f.h_advance_unscaled(id));
        prev = Some(id);
    }
    w * scale(f, super::canvas::font_px(font))
}

/// The words of a fillText as a path in user space: `align` (left/start, center, right/end) and `baseline`
/// (alphabetic, top, middle, bottom, hanging, ideographic) placed as a canvas places them on the em square, squeezed
/// across to `max_w` when wider.
pub fn text_path(
    font: &str,
    text: &str,
    x: f64,
    y: f64,
    align: &str,
    baseline: &str,
    max_w: Option<f64>,
) -> Option<Path> {
    let f = face(font);
    let px = super::canvas::font_px(font);
    let k = scale(f, px);
    let width = measure(font, text);
    let sx = match max_w {
        Some(m) if width > m && width > 0.0 => m / width,
        _ => 1.0,
    };
    let shown = width * sx;
    let x0 = match align {
        "center" => x - shown / 2.0,
        "right" | "end" => x - shown,
        _ => x,
    };
    // the em square: the face's ascent and descent scaled so they span one em
    let (asc, desc) = (f64::from(f.ascent_unscaled()), f64::from(f.descent_unscaled()));
    let em_asc = if asc - desc > 0.0 { px * asc / (asc - desc) } else { px * 0.8 };
    let y0 = match baseline {
        "top" | "hanging" => y + em_asc,
        "middle" => y + em_asc - px / 2.0,
        "bottom" | "ideographic" => y - (px - em_asc),
        _ => y,
    };
    let mut pb = PathBuilder::new();
    let mut pen = 0.0;
    let mut prev = None;
    for ch in text.chars() {
        let id = f.glyph_id(ch);
        if let Some(p) = prev {
            pen += f64::from(f.kern_unscaled(p, id));
        }
        if let Some(o) = f.outline(id) {
            let at =
                |p: ab_glyph::Point| ((x0 + (pen + f64::from(p.x)) * k * sx) as f32, (y0 - f64::from(p.y) * k) as f32);
            let mut last: Option<(f32, f32)> = None;
            for c in &o.curves {
                let (start, end) = match c {
                    OutlineCurve::Line(a, b) => (at(*a), at(*b)),
                    OutlineCurve::Quad(a, _, b) => (at(*a), at(*b)),
                    OutlineCurve::Cubic(a, _, _, b) => (at(*a), at(*b)),
                };
                if last != Some(start) {
                    if last.is_some() {
                        pb.close();
                    }
                    pb.move_to(start.0, start.1);
                }
                match c {
                    OutlineCurve::Line(..) => pb.line_to(end.0, end.1),
                    OutlineCurve::Quad(_, q, _) => {
                        let q = at(*q);
                        pb.quad_to(q.0, q.1, end.0, end.1)
                    }
                    OutlineCurve::Cubic(_, c1, c2, _) => {
                        let (c1, c2) = (at(*c1), at(*c2));
                        pb.cubic_to(c1.0, c1.1, c2.0, c2.1, end.0, end.1)
                    }
                }
                last = Some(end);
            }
            if last.is_some() {
                pb.close();
            }
        }
        pen += f64::from(f.h_advance_unscaled(id));
        prev = Some(id);
    }
    pb.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_measure_by_their_face_and_centre_on_their_point() {
        let w = measure("bold 20px Georgia, serif", "King");
        assert!(w > 30.0 && w < 50.0, "{w}");
        assert!(measure("bold 20px x", "King") > measure("20px x", "King"));
        let p = text_path("20px x", "N", 50.0, 50.0, "center", "middle", None).unwrap();
        let b = p.bounds();
        assert!(((b.left() + b.right()) / 2.0 - 50.0).abs() < 1.0 && ((b.top() + b.bottom()) / 2.0 - 50.0).abs() < 2.0);
        let squeezed = text_path("20px x", "Daggerfall", 0.0, 0.0, "left", "top", Some(20.0)).unwrap();
        assert!(squeezed.bounds().right() <= 20.5);
    }
}
