//! The continent's dots rasterised by hand, ported from `src/ui/inkRaster.js`: a pass of square dots in one pen,
//! laid into a coverage mask (SS x SS samples a device pixel, a sample inked when its centre is inside a square),
//! then the mask as the pass's alpha under the pen's solid colour. The union a non-zero fill makes, to the sample.

/// Samples a device pixel's side.
pub const RASTER_SS: usize = 4;

/// A coverage mask for a `w` x `h` tile.
#[derive(Debug, Clone, PartialEq)]
pub struct Coverage {
    pub w: usize,
    pub h: usize,
    pub ss: usize,
    pub mask: Vec<u8>,
    pub any: bool,
}

impl Coverage {
    /// `createCoverage`.
    pub fn new(w: usize, h: usize, ss: usize) -> Coverage {
        Coverage { w, h, ss, mask: vec![0; w * ss * h * ss], any: false }
    }

    /// `clearCoverage`: cleared for the next pass, its buffer kept.
    pub fn clear(&mut self) {
        if self.any {
            self.mask.fill(0);
        }
        self.any = false;
    }

    /// `stampSquare`: a square of `side` device pixels centred on `(cx, cy)`.
    pub fn stamp_square(&mut self, cx: f64, cy: f64, side: f64) {
        let (ss, sw, sh) = (self.ss as f64, (self.w * self.ss) as i64, (self.h * self.ss) as i64);
        let h = side / 2.0;
        // sample i's centre (i + 0.5) / ss is inside [cx - h, cx + h)
        let lo = |c: f64| ((c - h) * ss - 0.5).ceil() as i64;
        let hi = |c: f64| ((c + h) * ss - 0.5).ceil() as i64 - 1;
        let (i0, i1) = (lo(cx).max(0), hi(cx).min(sw - 1));
        let (j0, j1) = (lo(cy).max(0), hi(cy).min(sh - 1));
        if i1 < i0 || j1 < j0 {
            return;
        }
        for j in j0..=j1 {
            let row = (j * sw) as usize;
            self.mask[row + i0 as usize..=row + i1 as usize].fill(1);
        }
        self.any = true;
    }

    /// `coveragePixels`: RGBA, the pen's colour under each pixel's covered share as alpha (not premultiplied).
    pub fn pixels(&self, rgb: [u8; 3]) -> Vec<u8> {
        let (ss, sw) = (self.ss, self.w * self.ss);
        let full = (ss * ss) as f64;
        let mut out = vec![0u8; self.w * self.h * 4];
        for y in 0..self.h {
            for x in 0..self.w {
                let n: usize = (0..ss)
                    .map(|v| {
                        let row = (y * ss + v) * sw + x * ss;
                        self.mask[row..row + ss].iter().map(|&b| b as usize).sum::<usize>()
                    })
                    .sum();
                let o = (y * self.w + x) * 4;
                out[o..o + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], (n as f64 * 255.0 / full).round() as u8]);
            }
        }
        out
    }
}

/// `penRgb`: an `rgb(r, g, b)` or `rgba(...)` pen's channels; black for anything else.
pub fn pen_rgb(style: &str) -> [f64; 3] {
    let Some(inner) = style.strip_prefix("rgba(").or_else(|| style.strip_prefix("rgb(")) else { return [0.0; 3] };
    let v: Vec<f64> = inner.split([',', ')']).take(3).filter_map(|s| s.trim().parse().ok()).collect();
    if v.len() == 3 {
        [v[0], v[1], v[2]]
    } else {
        [0.0; 3]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coverage_matches_the_js() {
        // node: createCoverage(4,3); stampSquare(1.5,1.5,1.3); stampSquare(3.1,0.4,0.6); coveragePixels alphas
        let mut c = Coverage::new(4, 3, RASTER_SS);
        c.stamp_square(1.5, 1.5, 1.3);
        c.stamp_square(3.1, 0.4, 0.6);
        let a: Vec<u8> = c.pixels([10, 20, 30]).chunks(4).map(|p| p[3]).collect();
        assert_eq!(a, [16, 64, 64, 96, 64, 255, 64, 0, 16, 64, 16, 0]);
        c.clear();
        assert!(c.mask.iter().all(|&b| b == 0));
        assert_eq!(pen_rgb("rgba(1, 2.5,3,0.4)"), [1.0, 2.5, 3.0]);
        assert_eq!(pen_rgb("#fff"), [0.0; 3]);
    }
}
