//! An Iliac Hand card's back, ported from `paintIliacBack` in `src/render/iliacCardFaces.js`: the Bay's deep water in
//! a dark rounded frame, a wash of gold swells, a gold rule, the sea emblem in each corner and a compass rose at the
//! heart, its north marked. Painted with tiny-skia into RGBA at the card's size, for the app to upload once a size.

use tiny_skia::{Color, FillRule, LineCap, LineJoin, Mask, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

const FRAME_DARK: u32 = 0x2a2118;
const BACK_FIELD: u32 = 0x16384a;
const GOLD: u32 = 0xc9a24a;
const GOLD_DARK: u32 = 0x8a6a24;

fn paint(c: u32, a: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, (a * 255.0).round() as u8));
    p.anti_alias = true;
    p
}

/// The faces' `roundRect`: corners as quadratic curves.
fn round_rect(pb: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    let k = r.min(w / 2.0).min(h / 2.0);
    pb.move_to(x + k, y);
    pb.line_to(x + w - k, y);
    pb.quad_to(x + w, y, x + w, y + k);
    pb.line_to(x + w, y + h - k);
    pb.quad_to(x + w, y + h, x + w - k, y + h);
    pb.line_to(x + k, y + h);
    pb.quad_to(x, y + h, x, y + h - k);
    pb.line_to(x, y + k);
    pb.quad_to(x, y, x + k, y);
    pb.close();
}

fn rr(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let mut pb = PathBuilder::new();
    round_rect(&mut pb, x, y, w, h, r);
    pb.finish()
}

fn stroke(width: f32) -> Stroke {
    Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() }
}

/// `EMBLEM_PAINTERS.sea`: a curling wave over two rows of swell, in the unit box scaled by `size` at `(cx, cy)`.
fn sea(pix: &mut Pixmap, cx: f32, cy: f32, size: f32, ink: &Paint) {
    let t = Transform::from_scale(size, size).post_translate(cx, cy);
    let mut pb = PathBuilder::new();
    pb.move_to(-0.46, 0.02);
    pb.quad_to(-0.34, -0.42, 0.04, -0.42);
    pb.quad_to(0.34, -0.42, 0.3, -0.16);
    pb.quad_to(0.2, -0.28, 0.08, -0.2);
    pb.quad_to(-0.02, -0.1, 0.12, 0.02);
    pb.close();
    if let Some(p) = pb.finish() {
        pix.fill_path(&p, ink, FillRule::Winding, t, None);
    }
    let mut pb = PathBuilder::new();
    for y in [0.18f32, 0.36] {
        pb.move_to(-0.46, y);
        for i in 0..4 {
            let fi = i as f32;
            let amp = if i % 2 == 1 { 0.1 } else { -0.1 };
            pb.quad_to(-0.46 + 0.23 * fi + 0.115, y + amp, -0.46 + 0.23 * (fi + 1.0), y);
        }
    }
    if let Some(p) = pb.finish() {
        pix.stroke_path(&p, ink, &stroke(0.07), t, None);
    }
}

/// `paintIliacBack` at `w` x `h`, as straight (not premultiplied) RGBA.
pub fn iliac_back_rgba(w: u32, h: u32) -> Option<Vec<u8>> {
    let mut pix = Pixmap::new(w, h)?;
    let (wf, hf) = (w as f32, h as f32);
    let u = hf / 100.0;
    let (edge, r) = (3.0 * u, 4.0 * u);
    let id = Transform::identity();
    pix.fill_path(&rr(0.0, 0.0, wf, hf, r)?, &paint(FRAME_DARK, 1.0), FillRule::Winding, id, None);
    let field = rr(edge, edge, wf - 2.0 * edge, hf - 2.0 * edge, r - edge / 2.0)?;
    pix.fill_path(&field, &paint(BACK_FIELD, 1.0), FillRule::Winding, id, None);
    // the swells, clipped to the field
    let mut clip = Mask::new(w, h)?;
    clip.fill_path(&field, FillRule::Winding, true, id);
    let mut pb = PathBuilder::new();
    let (mut y, mut row) = (edge + 4.0 * u, 0);
    while y < hf {
        let mut x = -6.0 * u + (row % 2) as f32 * 3.0 * u;
        pb.move_to(x, y);
        while x < wf + 6.0 * u {
            pb.quad_to(x + 3.0 * u, y - 2.0 * u, x + 6.0 * u, y);
            x += 6.0 * u;
        }
        y += 6.0 * u;
        row += 1;
    }
    if let Some(p) = pb.finish() {
        pix.stroke_path(&p, &paint(GOLD, 0.28), &Stroke { width: 0.6 * u, ..Stroke::default() }, id, Some(&clip));
    }
    let rule = rr(edge + 2.5 * u, edge + 2.5 * u, wf - 2.0 * edge - 5.0 * u, hf - 2.0 * edge - 5.0 * u, 2.0 * u)?;
    pix.stroke_path(&rule, &paint(GOLD, 1.0), &Stroke { width: 1.2 * u, ..Stroke::default() }, id, None);
    for (x, y) in [
        (edge + 8.0 * u, edge + 8.0 * u),
        (wf - edge - 8.0 * u, edge + 8.0 * u),
        (edge + 8.0 * u, hf - edge - 8.0 * u),
        (wf - edge - 8.0 * u, hf - edge - 8.0 * u),
    ] {
        sea(&mut pix, x, y, 8.0 * u, &paint(GOLD, 0.8));
    }
    // the rose
    let (cx, cy, big) = (wf / 2.0, hf / 2.0, wf.min(hf) * 0.36);
    let at = Transform::from_translate(cx, cy);
    let circle = |rad: f32| PathBuilder::from_circle(0.0, 0.0, rad);
    pix.fill_path(&circle(big)?, &paint(BACK_FIELD, 1.0), FillRule::Winding, at, None);
    pix.stroke_path(&circle(big)?, &paint(GOLD, 1.0), &Stroke { width: 1.4 * u, ..Stroke::default() }, at, None);
    let thin = Stroke { width: 0.6 * u, ..Stroke::default() };
    pix.stroke_path(&circle(big * 0.86)?, &paint(GOLD, 1.0), &thin, at, None);
    let mut pb = PathBuilder::new();
    for k in 0..32 {
        let a = k as f32 * std::f32::consts::TAU / 32.0;
        let r0 = if k % 4 != 0 { big * 0.92 } else { big * 0.86 };
        pb.move_to(a.cos() * r0, a.sin() * r0);
        pb.line_to(a.cos() * big, a.sin() * big);
    }
    pix.stroke_path(&pb.finish()?, &paint(GOLD, 1.0), &thin, at, None);
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
    for (len, base, from) in [(big * 0.6, big * 0.12, FRAC_PI_4), (big * 0.98, big * 0.16, 0.0)] {
        for k in 0..4 {
            let a = from + k as f32 * FRAC_PI_2 - FRAC_PI_2;
            let tip = (a.cos() * len, a.sin() * len);
            let l = ((a - FRAC_PI_2).cos() * base, (a - FRAC_PI_2).sin() * base);
            let rt = ((a + FRAC_PI_2).cos() * base, (a + FRAC_PI_2).sin() * base);
            for (side, ink) in [(l, GOLD), (rt, GOLD_DARK)] {
                let mut pb = PathBuilder::new();
                pb.move_to(0.0, 0.0);
                pb.line_to(side.0, side.1);
                pb.line_to(tip.0, tip.1);
                pb.close();
                pix.fill_path(&pb.finish()?, &paint(ink, 1.0), FillRule::Winding, at, None);
            }
        }
    }
    pix.fill_path(&circle(big * 0.09)?, &paint(BACK_FIELD, 1.0), FillRule::Winding, at, None);
    pix.stroke_path(&circle(big * 0.09)?, &paint(GOLD, 1.0), &Stroke { width: 0.8 * u, ..Stroke::default() }, at, None);
    // the north mark: a bold N, 5u tall, centred over the rose (the JS sets it in Georgia)
    let (nh, nw) = (5.0 * u * 0.72, 5.0 * u * 0.55);
    let ny = -big - 4.0 * u;
    let mut pb = PathBuilder::new();
    pb.move_to(-nw / 2.0, ny + nh / 2.0);
    pb.line_to(-nw / 2.0, ny - nh / 2.0);
    pb.line_to(nw / 2.0, ny + nh / 2.0);
    pb.line_to(nw / 2.0, ny - nh / 2.0);
    pix.stroke_path(&pb.finish()?, &paint(GOLD, 1.0), &stroke(0.9 * u), at, None);
    Some(
        pix.pixels()
            .iter()
            .flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            })
            .collect(),
    )
}

/// CSS `filter: grayscale(k)` over straight RGBA: each pixel moved `k` of the way to its luminance.
pub fn greyscale(rgba: &mut [u8], k: f32) {
    for p in rgba.chunks_exact_mut(4) {
        let (r, g, b) = (f32::from(p[0]), f32::from(p[1]), f32::from(p[2]));
        let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        for (i, v) in [r, g, b].into_iter().enumerate() {
            p[i] = (v + (l - v) * k).round().clamp(0.0, 255.0) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_back_paints_its_field_rule_and_rose() {
        let (w, h) = (56u32, 80u32);
        let px = iliac_back_rgba(w, h).unwrap();
        let at = |x: u32, y: u32| px[((y * w + x) * 4) as usize..((y * w + x) * 4 + 4) as usize].to_vec();
        assert!(at(0, 0)[3] < 64, "the rounded corner is mostly clear");
        let f = at(w / 2, 3);
        assert!(f[2] > f[0] && f[3] == 255, "the deep-water field outside the rule: {f:?}");
        let c = at(w / 2, h / 2 - 10);
        assert!(c[0] > 0x80 && c[2] < 0x60, "the rose's north point is gold: {c:?}");
    }
}
