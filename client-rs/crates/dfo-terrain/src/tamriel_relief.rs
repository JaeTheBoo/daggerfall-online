//! src/world/tamriel/tamrielRelief.js: the continent's own relief, a height a cell (WOODS bytes), RELIEF_SCALE cells a
//! picture unit, laid on the trace of Daggerfall's own map. The trace's coast masks it: a cell at sea is 0, so the relief
//! never makes land or water, it only says how high the trace's land stands. A province's peaks are its highest share
//! of land past the Bay; a named range's summit is the relief's highest cell near the range's authored spine.
//!
//! The JS keeps the trace, the fit and its lines in module state; here the caller holds them, and the province reader
//! is the caller's (src/world/tamriel/tamrielLand.js provinceKeyAt, with its waterfront canal).

use crate::tamriel_land::{Fit, Trace, BAY_H, BAY_W};
use std::collections::HashMap;

/// How far inland (picture units) the land takes to rise from the shore to the relief's own height.
pub const RELIEF_COAST_REACH: f64 = 1.0;
/// The least the relief's land stands inland (WOODS bytes), over the kernel's dips.
pub const RELIEF_FLOOR: f64 = 8.0;
/// A province's peaks: its highest share of land (by the relief), and never land under this byte.
pub const PEAKS_SHARE: f64 = 0.08;
pub const PEAKS_FLOOR: u32 = 40;
/// A named range's summit is sought this far (picture units) from its authored spine; its zone is the peaks within
/// NAMED_REACH of the summit.
pub const NAMED_SEEK: f64 = 30.0;
pub const NAMED_REACH: f64 = 10.0;
/// Cells a picture unit, each way.
pub const RELIEF_SCALE: usize = 2;
/// A province's line where it has none (no relief, or no land of its own).
pub const NO_LINE: u32 = 256;

fn base64(text: &str) -> Vec<u8> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let (mut out, mut acc, mut bits) = (Vec::with_capacity(text.len() * 3 / 4), 0u32, 0);
    for v in text.bytes().filter_map(val) {
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}

/// decodeRelief: the cells from the data's run-length code, base64. A byte 1..255 is a cell; a 0, a count and a byte
/// is that many cells of the byte.
pub fn decode_relief(w: usize, h: usize, cells: &str) -> Vec<u8> {
    let (bin, mut out) = (base64(cells), vec![0u8; w * h]);
    let (mut i, mut k) = (0, 0);
    while i < bin.len() {
        if bin[i] == 0 {
            let n = bin[i + 1] as usize;
            out[k..k + n].fill(bin[i + 2]);
            k += n;
            i += 3;
        } else {
            out[k] = bin[i];
            k += 1;
            i += 1;
        }
    }
    out
}

/// maskRelief: a cell whose picture pixel is sea on `trace` is 0.
pub fn mask_relief(cells: &mut [u8], trace: &Trace) {
    let (s, w) = (RELIEF_SCALE, trace.w * RELIEF_SCALE);
    for (i, c) in cells.iter_mut().enumerate() {
        let (x, y) = (i % w, i / w);
        if trace.land[(y / s) * trace.w + x / s] == 0 {
            *c = 0;
        }
    }
}

/// The relief on a trace: its masked cells, `w` x `h` picture units.
pub struct Relief {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<u8>,
}

/// bayPictureRect at a fit.
fn bay_picture_rect(fit: &Fit) -> (f64, f64, f64, f64) {
    let ((x0, y0), (x1, y1)) = (fit.bay_to_picture(0.0, 0.0), fit.bay_to_picture(BAY_W, BAY_H));
    (x0, y0, x1, y1)
}

impl Relief {
    /// loadRelief: the cells for a trace when they are of its size (masked by its land), else None.
    pub fn load(trace: &Trace, w: usize, h: usize, scale: usize, cells: &str) -> Option<Relief> {
        if scale != RELIEF_SCALE || trace.w * RELIEF_SCALE != w || trace.h * RELIEF_SCALE != h {
            return None;
        }
        let mut c = decode_relief(w, h, cells);
        mask_relief(&mut c, trace);
        Some(Relief { w: trace.w, h: trace.h, cells: c })
    }

    /// reliefAt: the relief at a picture point (units), bilinear between the cells' centres, 0 off the grid.
    pub fn at(&self, px: f64, py: f64) -> f64 {
        let s = RELIEF_SCALE as f64;
        let (w, h) = ((self.w * RELIEF_SCALE) as i64, (self.h * RELIEF_SCALE) as i64);
        let (fx, fy) = (px * s - 0.5, py * s - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let (x0, y0) = (x0 as i64, y0 as i64);
        let at = |x: i64, y: i64| {
            if x < 0 || y < 0 || x >= w || y >= h {
                0.0
            } else {
                self.cells[(y * w + x) as usize] as f64
            }
        };
        (at(x0, y0) * (1.0 - tx) + at(x0 + 1, y0) * tx) * (1.0 - ty)
            + (at(x0, y0 + 1) * (1.0 - tx) + at(x0 + 1, y0 + 1) * tx) * ty
    }

    /// peaksLine for every province at once: the relief its highest PEAKS_SHARE of land past the Bay stands at or
    /// over, never under PEAKS_FLOOR. Look a province up with [`peaks_line`].
    pub fn peaks_lines(
        &self,
        fit: &Fit,
        province_key: impl Fn(f64, f64) -> Option<&'static str>,
    ) -> HashMap<&'static str, u32> {
        let (s, w) = (RELIEF_SCALE as f64, self.w * RELIEF_SCALE);
        let (bx0, by0, bx1, by1) = bay_picture_rect(fit);
        let mut counts: HashMap<&'static str, Vec<u32>> = HashMap::new();
        for (i, &v) in self.cells.iter().enumerate() {
            if v == 0 {
                continue;
            }
            let (px, py) = (((i % w) as f64 + 0.5) / s, ((i / w) as f64 + 0.5) / s);
            if px >= bx0 && px < bx1 && py >= by0 && py < by1 {
                continue;
            }
            let Some(key) = province_key(px, py) else { continue };
            let c = counts.entry(key).or_insert_with(|| vec![0; 257]);
            c[v as usize] += 1;
            c[256] += 1;
        }
        counts
            .into_iter()
            .map(|(key, c)| {
                let (mut line, mut above) = (NO_LINE, 0u32);
                for v in (0..=255).rev() {
                    above += c[v];
                    if above as f64 > c[256] as f64 * PEAKS_SHARE {
                        line = v as u32;
                        break;
                    }
                }
                (key, line.max(PEAKS_FLOOR))
            })
            .collect()
    }

    /// namedSummit: the highest cell of `province` within NAMED_SEEK of the range's authored spine `pts` (picture
    /// units), or None where the province holds none there.
    pub fn named_summit(
        &self,
        province: &str,
        pts: &[(f64, f64)],
        province_key: impl Fn(f64, f64) -> Option<&'static str>,
    ) -> Option<(f64, f64)> {
        let (s, w, h) = (RELIEF_SCALE as f64, self.w * RELIEF_SCALE, self.h * RELIEF_SCALE);
        let (mut best, mut at) = (0u8, None);
        for y in 0..h {
            for x in 0..w {
                let v = self.cells[y * w + x];
                if v <= best {
                    continue;
                }
                let (px, py) = ((x as f64 + 0.5) / s, (y as f64 + 0.5) / s);
                let near = pts
                    .iter()
                    .any(|&(qx, qy)| (px - qx) * (px - qx) + (py - qy) * (py - qy) <= NAMED_SEEK * NAMED_SEEK);
                if !near || province_key(px, py) != Some(province) {
                    continue;
                }
                best = v;
                at = Some((px, py));
            }
        }
        at
    }
}

/// peaksLine: a province's line from [`Relief::peaks_lines`], NO_LINE where it has none.
pub fn peaks_line(lines: &HashMap<&'static str, u32>, province: &str) -> u32 {
    lines.get(province).copied().unwrap_or(NO_LINE)
}
