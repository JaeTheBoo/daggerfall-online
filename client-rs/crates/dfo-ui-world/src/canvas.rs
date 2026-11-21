//! A small CPU canvas for the ink screens. The JS paints its maps on a 2D canvas (strokes, fills, rings); dfo-ui only
//! draws quads, so these screens paint here first and hand the picture to [`dfo_ui::gpu::UiRenderer::upload`] as a
//! [`UiImage`]. Fills use the non-zero rule sampled at pixel centres with 4x4 coverage, so edges come out smooth
//! enough for a hand-inked look. Text stays the caller's: it is drawn as classic bitmap-font quads over the picture.

use dfo_ui::image::UiImage;

/// A point in canvas pixels.
pub type Pt = (f64, f64);

/// An RGBA colour, each channel 0..1.
pub type Rgba = [f64; 4];

/// Samples per pixel side for coverage.
const SS: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    /// Straight-alpha RGBA, 0..1, top row first.
    px: Vec<[f64; 4]>,
}

impl Canvas {
    pub fn new(width: u32, height: u32) -> Canvas {
        Canvas { width, height, px: vec![[0.0; 4]; width as usize * height as usize] }
    }

    /// A canvas over an RGBA picture (the painting's own parchment, say), so ink lands on it.
    pub fn from_image(img: &UiImage) -> Canvas {
        let px = img.rgba.chunks_exact(4).map(|p| [0, 1, 2, 3].map(|i| p[i] as f64 / 255.0)).collect();
        Canvas { width: img.width, height: img.height, px }
    }

    /// Fill the whole canvas with `c`, replacing what is there.
    pub fn clear(&mut self, c: Rgba) {
        self.px.iter_mut().for_each(|p| *p = c);
    }

    /// The colour at `(x, y)`.
    pub fn get(&self, x: u32, y: u32) -> Rgba {
        self.px[(y * self.width + x) as usize]
    }

    /// Source-over one pixel with coverage `a` (0..1).
    fn blend(&mut self, x: usize, y: usize, c: Rgba, a: f64) {
        let sa = c[3] * a;
        if sa <= 0.0 {
            return;
        }
        let d = &mut self.px[y * self.width as usize + x];
        let oa = sa + d[3] * (1.0 - sa);
        if oa > 0.0 {
            for i in 0..3 {
                d[i] = (c[i] * sa + d[i] * d[3] * (1.0 - sa)) / oa;
            }
        }
        d[3] = oa;
    }

    /// drawImage at the origin: `top` laid source-over this canvas (sizes may differ; the overlap is drawn).
    pub fn draw_over(&mut self, top: &Canvas) {
        self.draw_over_at(top, 0, 0);
    }

    /// drawImage at `(dx, dy)`: `top` laid source-over this canvas there; only the overlap is drawn.
    pub fn draw_over_at(&mut self, top: &Canvas, dx: i64, dy: i64) {
        let (w, h) = (self.width as i64, self.height as i64);
        for ty in 0..top.height as i64 {
            let y = ty + dy;
            if y < 0 || y >= h {
                continue;
            }
            for tx in 0..top.width as i64 {
                let x = tx + dx;
                if x < 0 || x >= w {
                    continue;
                }
                let c = top.px[(ty * top.width as i64 + tx) as usize];
                self.blend(x as usize, y as usize, c, 1.0);
            }
        }
    }

    /// Source-over one whole pixel; off the canvas does nothing. Per-pixel washes use this, not a 1x1 `fill_rect`,
    /// which pays a whole polygon fill per pixel.
    pub fn blend_px(&mut self, x: usize, y: usize, c: Rgba) {
        if x < self.width as usize && y < self.height as usize {
            self.blend(x, y, c, 1.0);
        }
    }

    /// Fill a rectangle (canvas pixels) with `c`, blended.
    pub fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64, c: Rgba) {
        let r = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
        self.fill_polys(&[&r], c);
    }

    /// Fill one or more closed rings together under the non-zero rule (a ring inside another with the opposite
    /// winding is a hole).
    pub fn fill_polys(&mut self, rings: &[&[Pt]], c: Rgba) {
        self.cover_polys(rings, c, false);
    }

    /// Cut rings out of the picture under the non-zero rule (`destination-out`): what is there loses its alpha by
    /// the rings' coverage.
    pub fn erase_polys(&mut self, rings: &[&[Pt]]) {
        self.cover_polys(rings, [0.0; 4], true);
    }

    fn cover_polys(&mut self, rings: &[&[Pt]], c: Rgba, erase: bool) {
        let edges: Vec<(Pt, Pt)> = rings
            .iter()
            .filter(|r| r.len() >= 3)
            .flat_map(|r| (0..r.len()).map(move |i| (r[i], r[(i + 1) % r.len()])))
            .filter(|(a, b)| a.1 != b.1)
            .collect();
        if edges.is_empty() {
            return;
        }
        let (mut y0, mut y1) = (f64::MAX, f64::MIN);
        for (a, b) in &edges {
            y0 = y0.min(a.1.min(b.1));
            y1 = y1.max(a.1.max(b.1));
        }
        let (w, h) = (self.width as usize, self.height as usize);
        let py0 = (y0.floor().max(0.0)) as usize;
        let py1 = (y1.ceil().min(h as f64)).max(0.0) as usize;
        let mut cover = vec![0.0f64; w];
        let mut xs: Vec<(f64, i32)> = Vec::new();
        let mut touched = (0usize, 0usize);
        for py in py0..py1 {
            // only the last row's span holds coverage
            if touched.0 < touched.1 {
                cover[touched.0..touched.1].iter_mut().for_each(|v| *v = 0.0);
            }
            touched = (usize::MAX, 0usize);
            for s in 0..SS {
                let sy = py as f64 + (s as f64 + 0.5) / SS as f64;
                xs.clear();
                for (a, b) in &edges {
                    let (lo, hi) = if a.1 < b.1 { (a, b) } else { (b, a) };
                    if sy >= lo.1 && sy < hi.1 {
                        let x = a.0 + (sy - a.1) * (b.0 - a.0) / (b.1 - a.1);
                        xs.push((x, if a.1 < b.1 { 1 } else { -1 }));
                    }
                }
                xs.sort_by(|p, q| p.0.total_cmp(&q.0));
                // spans where the winding is non-zero
                let (mut wind, mut start) = (0, 0.0);
                for &(x, d) in xs.iter() {
                    let before = wind;
                    wind += d;
                    if before == 0 {
                        start = x;
                        continue;
                    }
                    if wind != 0 {
                        continue;
                    }
                    let end = x;
                    for sx in 0..SS {
                        let off = (sx as f64 + 0.5) / SS as f64;
                        let first = (start - off).ceil().max(0.0);
                        let last = (end - off).ceil().min(w as f64);
                        let (mut x, last) = (first as usize, last.max(0.0) as usize);
                        while x < last {
                            cover[x] += 1.0 / (SS * SS) as f64;
                            touched = (touched.0.min(x), touched.1.max(x + 1));
                            x += 1;
                        }
                    }
                }
            }
            let from = touched.0.min(w);
            for (x, &k) in cover.iter().enumerate().take(touched.1).skip(from) {
                if k > 0.0 && erase {
                    self.px[py * w + x][3] *= 1.0 - k.min(1.0);
                } else if k > 0.0 {
                    self.blend(x, py, c, k.min(1.0));
                }
            }
        }
    }

    /// Fill one closed ring.
    pub fn fill_poly(&mut self, ring: &[Pt], c: Rgba) {
        self.fill_polys(&[ring], c);
    }

    /// A circle filled with `c`.
    pub fn fill_circle(&mut self, at: Pt, r: f64, c: Rgba) {
        self.fill_poly(&circle(at, r), c);
    }

    /// A ring of pen width `pen` round `at`.
    pub fn stroke_circle(&mut self, at: Pt, r: f64, pen: f64, c: Rgba) {
        let outer = circle(at, r + pen / 2.0);
        let mut inner = circle(at, (r - pen / 2.0).max(0.0));
        inner.reverse();
        self.fill_polys(&[&outer, &inner], c);
    }

    /// An open polyline of pen width `pen` with round joins and caps, drawn in one fill so it never darkens where
    /// its own segments overlap.
    pub fn stroke(&mut self, pts: &[Pt], pen: f64, c: Rgba) {
        if pts.is_empty() {
            return;
        }
        let r = pen / 2.0;
        let mut rings: Vec<Vec<Pt>> = Vec::new();
        for w in pts.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = dx.hypot(dy);
            if len == 0.0 {
                continue;
            }
            let (nx, ny) = (-dy / len * r, dx / len * r);
            let mut q = vec![(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)];
            // one winding for every piece, so the union fills under the non-zero rule
            if signed_area(&q) < 0.0 {
                q.reverse();
            }
            rings.push(q);
        }
        if r >= 0.75 {
            for p in pts {
                rings.push(circle(*p, r));
            }
        }
        let refs: Vec<&[Pt]> = rings.iter().map(|r| r.as_slice()).collect();
        self.fill_polys(&refs, c);
    }

    /// Several open polylines stroked in one fill (a canvas path of many sub-paths, stroked once).
    pub fn stroke_paths(&mut self, paths: &[Vec<Pt>], pen: f64, c: Rgba) {
        let r = pen / 2.0;
        let mut rings: Vec<Vec<Pt>> = Vec::new();
        for pts in paths {
            for w in pts.windows(2) {
                let (a, b) = (w[0], w[1]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let len = dx.hypot(dy);
                if len == 0.0 {
                    continue;
                }
                let (nx, ny) = (-dy / len * r, dx / len * r);
                let mut q =
                    vec![(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)];
                if signed_area(&q) < 0.0 {
                    q.reverse();
                }
                rings.push(q);
            }
            if r >= 0.75 {
                rings.extend(pts.iter().map(|p| circle(*p, r)));
            }
        }
        let refs: Vec<&[Pt]> = rings.iter().map(|r| r.as_slice()).collect();
        self.fill_polys(&refs, c);
    }

    /// A closed ring's outline.
    pub fn stroke_ring(&mut self, ring: &[Pt], pen: f64, c: Rgba) {
        let mut pts = ring.to_vec();
        if let Some(&first) = ring.first() {
            pts.push(first);
        }
        self.stroke(&pts, pen, c);
    }

    /// A dashed polyline: `dash` drawn, `gap` skipped, along its length.
    pub fn stroke_dashed(&mut self, pts: &[Pt], pen: f64, dash: f64, gap: f64, c: Rgba) {
        let mut on = true;
        let mut left = dash;
        let mut run: Vec<Pt> = pts.first().copied().into_iter().collect();
        for w in pts.windows(2) {
            let (mut a, b) = (w[0], w[1]);
            let mut seg = (b.0 - a.0).hypot(b.1 - a.1);
            while seg > left {
                let t = left / seg;
                let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                if on {
                    run.push(p);
                    self.stroke(&run, pen, c);
                }
                run = vec![p];
                on = !on;
                seg -= left;
                a = p;
                left = if on { dash } else { gap };
            }
            left -= seg;
            if on {
                run.push(b);
            }
        }
        if on && run.len() > 1 {
            self.stroke(&run, pen, c);
        }
    }

    /// The picture as 8-bit RGBA for upload.
    pub fn image(&self) -> UiImage {
        let rgba = self.px.iter().flat_map(|p| p.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)).collect();
        UiImage { width: self.width, height: self.height, rgba }
    }
}

/// A circle as a ring, enough sides to look round at its size.
pub fn circle(at: Pt, r: f64) -> Vec<Pt> {
    let n = ((r * 2.0).ceil() as usize).clamp(8, 96);
    (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            (at.0 + r * a.cos(), at.1 + r * a.sin())
        })
        .collect()
}

/// The ring's signed area (positive is clockwise on a y-down screen).
pub fn signed_area(ring: &[Pt]) -> f64 {
    dfo_js::sum((0..ring.len()).map(|i| {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        a.0 * b.1 - b.0 * a.1
    })) / 2.0
}

/// A `#rrggbb` colour at alpha `a`.
pub fn hex(rgb: u32, a: f64) -> Rgba {
    [((rgb >> 16) & 255) as f64 / 255.0, ((rgb >> 8) & 255) as f64 / 255.0, (rgb & 255) as f64 / 255.0, a]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rect_covers_its_pixels_and_no_others() {
        let mut c = Canvas::new(8, 8);
        c.fill_rect(2.0, 2.0, 3.0, 2.0, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(c.get(2, 2), [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(c.get(4, 3), [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(c.get(5, 3)[3], 0.0);
        assert_eq!(c.get(1, 2)[3], 0.0);
        assert_eq!(c.get(2, 4)[3], 0.0);
    }

    #[test]
    fn a_half_covered_pixel_is_half_blended() {
        let mut c = Canvas::new(4, 4);
        c.fill_rect(0.5, 0.0, 2.0, 1.0, [1.0, 1.0, 1.0, 1.0]);
        assert!((c.get(0, 0)[3] - 0.5).abs() < 1e-9);
        assert_eq!(c.get(1, 0)[3], 1.0);
    }

    #[test]
    fn a_ring_has_a_hole() {
        let mut c = Canvas::new(21, 21);
        c.stroke_circle((10.5, 10.5), 7.0, 2.0, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(c.get(10, 10)[3], 0.0);
        assert!(c.get(17, 10)[3] > 0.9);
    }

    #[test]
    fn an_overlapping_stroke_is_one_coat() {
        let mut c = Canvas::new(20, 20);
        c.stroke(&[(2.0, 10.0), (18.0, 10.0), (10.0, 10.0)], 4.0, [0.0, 0.0, 0.0, 0.5]);
        assert!((c.get(12, 10)[3] - 0.5).abs() < 1e-9);
    }

    #[test]
    fn dashes_leave_gaps() {
        let mut c = Canvas::new(40, 4);
        c.stroke_dashed(&[(0.0, 2.0), (40.0, 2.0)], 1.0, 4.0, 4.0, [1.0; 4]);
        assert!(c.get(2, 1)[3] > 0.4);
        assert_eq!(c.get(6, 1)[3], 0.0);
        assert!(c.get(10, 1)[3] > 0.4);
    }
}
