//! A long list draws the rows in view, not all of them (`src/ui/virtualRows.js`): past [`VIRTUAL_MIN`] rows only the
//! lines in the visible band and an overscan margin round it are drawn, and two gaps stand in for the rest at the
//! height those rows would take, so the scroll bar and every drawn row's place are the whole list's own.
//!
//! The JS measures DOM nodes; here the caller hands each row's height when it knows it (a row not yet drawn takes the
//! mean of the known ones) and the scroll offset, and [`VirtualRows::window`] answers the range to draw and the gaps.

pub const VIRTUAL_MIN: usize = 120;
/// The rows drawn before the first measure.
pub const VIRTUAL_FIRST: usize = 48;
/// The margin beyond the band, as a share of its height.
pub const OVERSCAN: f64 = 0.5;
pub const OVERSCAN_LINES: usize = 2;

/// The range to draw and the gaps above and below it, in the list's pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowWindow {
    pub start: usize,
    pub end: usize,
    pub top_gap: f64,
    pub foot_gap: f64,
}

/// A list's rows laid out `cols` to a line with `gap` between lines; `sizes[i]` the height of row `i` once known.
#[derive(Debug, Clone, PartialEq)]
pub struct VirtualRows {
    pub cols: usize,
    pub gap: f64,
    pub sizes: Vec<Option<f64>>,
}

impl VirtualRows {
    pub fn new(total: usize, cols: usize, gap: f64) -> Self {
        VirtualRows { cols: cols.max(1), gap, sizes: vec![None; total] }
    }

    fn guess(&self) -> f64 {
        let known: Vec<f64> = self.sizes.iter().flatten().copied().filter(|&h| h > 0.0).collect();
        if known.is_empty() {
            0.0
        } else {
            dfo_js::sum(known.iter().copied()) / known.len() as f64
        }
    }

    pub fn lines(&self) -> usize {
        self.sizes.len().div_ceil(self.cols)
    }

    /// `pitchOf`: a line's tallest row and the gap.
    pub fn pitch(&self, line: usize) -> f64 {
        let guess = self.guess();
        let i0 = line * self.cols;
        let e = (i0 + self.cols).min(self.sizes.len());
        let h = (i0..e).map(|i| self.sizes[i].filter(|&s| s > 0.0).unwrap_or(guess)).fold(0.0, f64::max);
        h + self.gap
    }

    fn span(&self, a: usize, b: usize) -> f64 {
        dfo_js::sum((a..b).map(|l| self.pitch(l)))
    }

    /// `lineAt`: the line under list offset `y`.
    pub fn line_at(&self, y: f64) -> usize {
        let lines = self.lines();
        if y.is_nan() || y <= 0.0 {
            return 0;
        }
        let mut s = 0.0;
        for l in 0..lines {
            s += self.pitch(l);
            if s > y {
                return l;
            }
        }
        lines.saturating_sub(1)
    }

    /// The rows for a view of `view_h` pixels scrolled `scroll` pixels down the list. A list under [`VIRTUAL_MIN`]
    /// is drawn whole.
    pub fn window(&self, scroll: f64, view_h: f64) -> RowWindow {
        let total = self.sizes.len();
        let lines = self.lines();
        if total < VIRTUAL_MIN || lines == 0 {
            return RowWindow { start: 0, end: total, top_gap: 0.0, foot_gap: 0.0 };
        }
        let (v0, v1) = (self.line_at(scroll), self.line_at(scroll + view_h));
        let pitch0 = self.pitch(v0);
        let over = OVERSCAN_LINES.max((view_h * OVERSCAN / if pitch0 > 0.0 { pitch0 } else { 1.0 }).ceil() as usize);
        let first = v0.saturating_sub(over);
        let last = (v1 + over).min(lines - 1);
        let (start, end) = (first * self.cols, ((last + 1) * self.cols).min(total));
        let (above, below) = (start / self.cols, end.div_ceil(self.cols));
        let top_gap = if above > 0 { self.span(0, above) - self.gap } else { 0.0 };
        let foot_gap = if below < lines { self.span(below, lines) - self.gap } else { 0.0 };
        RowWindow { start, end, top_gap: top_gap.max(0.0), foot_gap: foot_gap.max(0.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_lists_draw_whole_and_long_ones_a_band() {
        let v = VirtualRows::new(50, 1, 2.0);
        assert_eq!(v.window(400.0, 300.0), RowWindow { start: 0, end: 50, top_gap: 0.0, foot_gap: 0.0 });
        let mut v = VirtualRows::new(700, 1, 2.0);
        v.sizes.iter_mut().for_each(|s| *s = Some(18.0));
        let w = v.window(2000.0, 300.0);
        // 20px a line: line 100 at the top, 115 at the foot; the overscan is ceil(150 / 20) = 8 lines
        assert_eq!((w.start, w.end), (92, 124));
        assert_eq!(w.top_gap, 92.0 * 20.0 - 2.0);
        assert_eq!(w.foot_gap, (700.0 - 124.0) * 20.0 - 2.0);
    }

    #[test]
    fn a_grid_keeps_whole_lines_and_unknown_rows_take_the_mean() {
        let mut v = VirtualRows::new(300, 4, 0.0);
        v.sizes[0] = Some(30.0);
        v.sizes[1] = Some(10.0);
        assert_eq!(v.pitch(10), 20.0);
        assert_eq!(v.pitch(0), 30.0);
        let w = v.window(0.0, 100.0);
        assert_eq!(w.start % 4, 0);
        assert_eq!(w.end % 4, 0);
    }
}
