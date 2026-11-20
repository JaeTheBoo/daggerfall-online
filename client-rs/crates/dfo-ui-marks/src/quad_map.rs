//! The quad map, ported from `src/ui/quadMap.js`: a flat sheet's rectangle to the four screen corners its picture
//! lands on under the held pose's perspective, and back. A flat quad under a projective camera is a homography, so
//! both ways are one 3x3 matrix and its inverse.
//!
//! Departure: the JS spreads the matrix into a CSS `matrix3d` for a DOM canvas; here [`matrix4_of`] gives the same
//! sixteen numbers (column-major) for the renderer to draw the sheet's texture with.

/// A 3x3 homography, row-major.
pub type Homography = [f64; 9];

/// `unitSquareTo`: the homography taking (0,0)-(1,0)-(1,1)-(0,1) to the four points (Heckbert's adjugate method).
pub fn unit_square_to(p: [(f64, f64); 4]) -> Option<Homography> {
    let [(x0, y0), (x1, y1), (x2, y2), (x3, y3)] = p;
    let (dx1, dx2, dx3) = (x1 - x2, x3 - x2, x0 - x1 + x2 - x3);
    let (dy1, dy2, dy3) = (y1 - y2, y3 - y2, y0 - y1 + y2 - y3);
    let (mut g, mut h) = (0.0, 0.0);
    if dx3.abs() > 1e-12 || dy3.abs() > 1e-12 {
        let det = dx1 * dy2 - dx2 * dy1;
        if det.abs() < 1e-12 {
            return None;
        }
        g = (dx3 * dy2 - dx2 * dy3) / det;
        h = (dx1 * dy3 - dx3 * dy1) / det;
    }
    Some([x1 - x0 + g * x1, x3 - x0 + h * x3, x0, y1 - y0 + g * y1, y3 - y0 + h * y3, y0, g, h, 1.0])
}

/// `sheetToCorners`: the sheet's (0,0)-(w,h) rectangle to the corners.
pub fn sheet_to_corners(w: f64, h: f64, corners: [(f64, f64); 4]) -> Option<Homography> {
    let m = unit_square_to(corners)?;
    if !(w > 0.0 && h > 0.0) {
        return None;
    }
    Some([m[0] / w, m[1] / h, m[2], m[3] / w, m[4] / h, m[5], m[6] / w, m[7] / h, m[8]])
}

/// `applyH`.
pub fn apply_h(m: &Homography, x: f64, y: f64) -> Option<(f64, f64)> {
    let d = m[6] * x + m[7] * y + m[8];
    if d.abs() < 1e-12 {
        return None;
    }
    Some(((m[0] * x + m[1] * y + m[2]) / d, (m[3] * x + m[4] * y + m[5]) / d))
}

/// `invertH`.
pub fn invert_h(m: &Homography) -> Option<Homography> {
    let [a, b, c, d, e, f, g, h, i] = *m;
    let (aa, bb, cc) = (e * i - f * h, -(d * i - f * g), d * h - e * g);
    let det = a * aa + b * bb + c * cc;
    if det.abs() < 1e-12 {
        return None;
    }
    let (dd, ee, ff) = (-(b * i - c * h), a * i - c * g, -(a * h - b * g));
    let (gg, ii, jj) = (b * f - c * e, -(a * f - c * d), a * e - b * d);
    Some([aa / det, dd / det, gg / det, bb / det, ee / det, ii / det, cc / det, ff / det, jj / det])
}

/// `matrix3dOf`'s numbers: the 3x3 spread into a column-major 4x4 with z untouched.
pub fn matrix4_of(m: &Homography) -> [f64; 16] {
    let [a, b, c, d, e, f, g, h, i] = *m;
    [a, d, 0.0, g, b, e, 0.0, h, 0.0, 0.0, 1.0, 0.0, c, f, 0.0, i]
}

/// One placement: the forward map, its inverse and the corners' box `[x, y, w, h]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadPlacement {
    pub h: Homography,
    pub inv: Homography,
    pub bbox: [f64; 4],
}

impl QuadPlacement {
    /// A screen point on the sheet, or `None` beyond the paper plane's vanishing line (the divisor is positive on
    /// the sheet's side for every winding).
    pub fn to_sheet(&self, sx: f64, sy: f64) -> Option<(f64, f64)> {
        let v = &self.inv;
        let d = v[6] * sx + v[7] * sy + v[8];
        if d.is_nan() || d <= 1e-12 {
            return None;
        }
        Some(((v[0] * sx + v[1] * sy + v[2]) / d, (v[3] * sx + v[4] * sy + v[5]) / d))
    }

    pub fn to_screen(&self, px: f64, py: f64) -> Option<(f64, f64)> {
        apply_h(&self.h, px, py)
    }
}

/// `quadPlacement`: `None` for corners that are not finite, degenerate, or a sheet turned nearly edge-on (its area
/// under a fiftieth of its longest edge squared), which could not be read or picked.
pub fn quad_placement(w: f64, h: f64, corners: [(f64, f64); 4]) -> Option<QuadPlacement> {
    if corners.iter().any(|p| !p.0.is_finite() || !p.1.is_finite()) {
        return None;
    }
    let fwd = sheet_to_corners(w, h, corners)?;
    let inv = invert_h(&fwd)?;
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    let (mut area, mut edge2) = (0.0f64, 0.0f64);
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        (x0, y0, x1, y1) = (x0.min(a.0), y0.min(a.1), x1.max(a.0), y1.max(a.1));
        area += a.0 * b.1 - b.0 * a.1;
        edge2 = edge2.max((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2));
    }
    if area.abs() / 2.0 <= 0.02 * edge2 {
        return None;
    }
    Some(QuadPlacement { h: fwd, inv, bbox: [x0, y0, x1 - x0, y1 - y0] })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: (f64, f64), b: (f64, f64)) -> bool {
        (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
    }

    #[test]
    fn placement_matches_the_js() {
        // node: quadPlacement(200, 100, [[10,20],[230,30],[210,150],[20,140]])
        let q = quad_placement(200.0, 100.0, [(10.0, 20.0), (230.0, 30.0), (210.0, 150.0), (20.0, 140.0)]).unwrap();
        assert!((q.h[0] - 1.085).abs() < 1e-12 && (q.h[7] - 0.001565217391304348).abs() < 1e-15);
        assert!(near(q.to_sheet(100.0, 80.0).unwrap(), (83.44564638764712, 42.93612510669126)));
        assert!(near(q.to_screen(50.0, 50.0).unwrap(), (65.87462082912032, 86.84529828109203)));
        assert!(near(q.to_screen(200.0, 100.0).unwrap(), (210.0, 150.0)));
        assert_eq!(q.bbox, [10.0, 20.0, 220.0, 130.0]);
        assert_eq!(matrix4_of(&q.h)[12..], [10.0, 20.0, 0.0, 1.0]);
        // edge-on
        assert!(quad_placement(200.0, 100.0, [(0.0, 0.0), (100.0, 0.0), (200.0, 1.0), (100.0, 1.0)]).is_none());
    }
}
