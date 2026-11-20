//! The open PvP zone on the world map, ported from `src/ui/wild/wildMapInk.js`: the ash-and-blood fog inside the
//! zone, the red line round it, the player's remains, the Greater Giants' skulls, the locked halls, the crows over
//! them and the legend's key chip.
//!
//! Departures: the fog is laid cell-exact inside the zone (the JS clips it to the smoothed edge), and the flames
//! along the line (`paintWildFlames`) are not drawn.

use super::zone::{ink_res, Chain, WildMask};
use crate::canvas::{hex, Canvas, Rgba};
use crate::town::SheetView;

pub const FOG_RES: usize = 6;
pub const FOG_FEATHER_PX: f64 = 2.5;
pub const FOG_ASH: [f64; 3] = [46.0, 40.0, 38.0];
pub const FOG_BLOOD: [f64; 3] = [92.0, 18.0, 14.0];
/// `WILD_LINE`: the line's halo, its red and its bright dash.
pub const LINE_HALO: Rgba = [28.0 / 255.0, 6.0 / 255.0, 4.0 / 255.0, 0.55];
pub const LINE_RED: Rgba = [0xb3 as f64 / 255.0, 0x26 as f64 / 255.0, 0x1a as f64 / 255.0, 1.0];
pub const LINE_BRIGHT: Rgba = [235.0 / 255.0, 72.0 / 255.0, 52.0 / 255.0, 0.95];
const LINE_SHADOW: Rgba = [28.0 / 255.0, 6.0 / 255.0, 4.0 / 255.0, 0.22];
/// "Your remains".
pub const REMAINS_LABEL: &str = "Your remains";

fn lattice(x: i64, y: i64, seed: i64) -> f64 {
    let mut h = (x as i32).wrapping_mul(374761393).wrapping_add((y as i32).wrapping_mul(668265263));
    h = h.wrapping_add((seed as i32).wrapping_mul(2147483647));
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1274126177);
    ((h ^ ((h as u32) >> 16) as i32) as u32) as f64 / 4294967295.0
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn value_noise(x: f64, y: f64, seed: i64) -> f64 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (smooth(x - xi), smooth(y - yi));
    let (xi, yi) = (xi as i64, yi as i64);
    let (a, b) = (lattice(xi, yi, seed), lattice(xi + 1, yi, seed));
    let (c, d) = (lattice(xi, yi + 1, seed), lattice(xi + 1, yi + 1, seed));
    a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy
}

/// `fogNoise`: three octaves of value noise, 0..1.
pub fn fog_noise(x: f64, y: f64) -> f64 {
    value_noise(x, y, 7) * 0.55 + value_noise(x * 2.03, y * 2.03, 13) * 0.3 + value_noise(x * 4.11, y * 4.11, 29) * 0.15
}

/// `fogPixels`: the fog as RGBA, `res` pixels a cell, feathered at the zone's edge. Answers the picture, its size
/// and its world corner.
pub fn fog_pixels(mask: &WildMask, res: usize) -> Option<super::zone::Pixels> {
    let (x0, y0, x1, y1) = mask.bounds?;
    let (mw, mh) = (x1 - x0 + 1, y1 - y0 + 1);
    let reach = FOG_FEATHER_PX.ceil() as i64 + 1;
    let mut depth = vec![0.0f64; mw * mh];
    for y in 0..mh {
        for x in 0..mw {
            let (gx, gy) = ((x0 + x) as i64, (y0 + y) as i64);
            if !mask.is_in(gx, gy) {
                continue;
            }
            let mut d = reach;
            let mut r = 1;
            while r <= reach && d == reach {
                let mut k = -r;
                while k <= r && d == reach {
                    if !mask.is_in(gx + k, gy - r)
                        || !mask.is_in(gx + k, gy + r)
                        || !mask.is_in(gx - r, gy + k)
                        || !mask.is_in(gx + r, gy + k)
                    {
                        d = r;
                    }
                    k += 1;
                }
                r += 1;
            }
            depth[y * mw + x] = d as f64;
        }
    }
    let (w, h) = (mw * res, mh * res);
    let mut data = vec![0u8; w * h * 4];
    let at = |x: i64, y: i64| {
        if x >= 0 && y >= 0 && (x as usize) < mw && (y as usize) < mh {
            depth[y as usize * mw + x as usize]
        } else {
            0.0
        }
    };
    let clamp8 = |v: f64| v.clamp(0.0, 255.0).round_ties_even() as u8;
    for py in 0..h {
        let my = py as f64 / res as f64;
        let iy = (mh - 1).min(my.floor() as usize) as i64;
        for px in 0..w {
            let mx = px as f64 / res as f64;
            let ix = (mw - 1).min(mx.floor() as usize) as i64;
            let (fx, fy) = (mx - ix as f64 - 0.5, my - iy as f64 - 0.5);
            let (sx, sy) = (if fx < 0.0 { -1 } else { 1 }, if fy < 0.0 { -1 } else { 1 });
            let (ax, ay) = (fx.abs(), fy.abs());
            let dd = at(ix, iy) * (1.0 - ax) * (1.0 - ay)
                + at(ix + sx, iy) * ax * (1.0 - ay)
                + at(ix, iy + sy) * (1.0 - ax) * ay
                + at(ix + sx, iy + sy) * ax * ay;
            let edge = ((dd - 0.35) / FOG_FEATHER_PX).clamp(0.0, 1.0);
            if edge <= 0.0 {
                continue;
            }
            let n = fog_noise((x0 as f64 + mx) * 0.55, (y0 as f64 + my) * 0.55);
            let heart = ((dd - 1.0) / (reach as f64 + 1.0)).clamp(0.0, 1.0);
            let a = edge * (0.42 + 0.38 * n) * (0.85 + 0.15 * heart);
            let t = (0.25 + heart * 0.45 + (n - 0.5) * 0.5).clamp(0.0, 1.0);
            let o = (py * w + px) * 4;
            for i in 0..3 {
                data[o + i] = clamp8(FOG_ASH[i] + (FOG_BLOOD[i] - FOG_ASH[i]) * t);
            }
            data[o + 3] = (255.0 * a.min(0.78)).round() as u8;
        }
    }
    Some((data, w, h, mask.world(x0 as f64, y0 as f64)))
}

/// `wildInk`: the fog picture and the zone's edge chains, ready to paint.
#[derive(Debug, Clone, PartialEq)]
pub struct WildInk {
    pub fog: Vec<u8>,
    pub fog_w: usize,
    pub fog_h: usize,
    pub res: usize,
    /// World corner and size of the fog, world pixels.
    pub x0: f64,
    pub y0: f64,
    pub w: f64,
    pub h: f64,
    pub chains: Vec<Chain>,
}

impl WildInk {
    /// `chains`: the zone's smoothed edge (the caller's `zoneLine`, or [`super::zone::ZoneInk::edge`]).
    pub fn new(mask: &WildMask, chains: Vec<Chain>) -> Option<WildInk> {
        let res = ink_res(mask, FOG_RES);
        let (fog, fog_w, fog_h, (x0, y0)) = fog_pixels(mask, res)?;
        let cell = mask.cell;
        Some(WildInk {
            fog,
            fog_w,
            fog_h,
            res,
            x0,
            y0,
            w: fog_w as f64 / res as f64 * cell,
            h: fog_h as f64 / res as f64 * cell,
            chains,
        })
    }
}

/// `paintWildZone`: the fog at `fog` strength, then the line: a soft shadow, the halo, the red and (near) the bright
/// dash. No line runs along the map's own top edge.
pub fn paint_wild_zone(c: &mut Canvas, view: &SheetView, ink: &WildInk, far: bool, fog: f64) {
    let (ax, ay) = view.to_paper(ink.x0, ink.y0);
    let (bw, bh) = (ink.w * view.scale, ink.h * view.scale);
    let (pw, ph) = (c.width as f64, c.height as f64);
    if ax > pw || ay > ph || ax + bw < 0.0 || ay + bh < 0.0 {
        return;
    }
    let (y_lo, y_hi) = (ay.max(0.0) as u32, (ay + bh).min(ph).max(0.0) as u32);
    let (x_lo, x_hi) = (ax.max(0.0) as u32, (ax + bw).min(pw).max(0.0) as u32);
    for y in y_lo..y_hi {
        for x in x_lo..x_hi {
            let fx = ((x as f64 + 0.5 - ax) / bw * ink.fog_w as f64) as usize;
            let fy = ((y as f64 + 0.5 - ay) / bh * ink.fog_h as f64) as usize;
            if fx >= ink.fog_w || fy >= ink.fog_h {
                continue;
            }
            let o = (fy * ink.fog_w + fx) * 4;
            let a = ink.fog[o + 3] as f64 / 255.0 * fog;
            if a > 0.0 {
                let p = &ink.fog[o..o + 3];
                c.fill_rect(
                    x as f64,
                    y as f64,
                    1.0,
                    1.0,
                    [p[0] as f64 / 255.0, p[1] as f64 / 255.0, p[2] as f64 / 255.0, a],
                );
            }
        }
    }
    let top_y = if ink.y0 == 0.0 { 1.0 } else { f64::NEG_INFINITY };
    let mut runs: Vec<Vec<(f64, f64)>> = Vec::new();
    for chain in &ink.chains {
        let mut run: Vec<(f64, f64)> = Vec::new();
        for (i, p) in chain.iter().enumerate() {
            let skip = i > 0 && p.1 < top_y && chain[i - 1].1 < top_y;
            if skip && run.len() > 1 {
                runs.push(std::mem::take(&mut run));
            } else if skip {
                run.clear();
            }
            run.push(view.to_paper(p.0, p.1));
        }
        if run.len() > 1 {
            runs.push(run);
        }
    }
    let s = view.scale;
    for (pen, col) in [
        ((s * 1.7).clamp(7.0, 13.0), LINE_SHADOW),
        ((s * 0.9).clamp(3.5, 7.0), LINE_HALO),
        ((s * 0.38).clamp(1.6, 3.0), LINE_RED),
    ] {
        for r in &runs {
            c.stroke(r, pen, col);
        }
    }
    if !far {
        for r in &runs {
            c.stroke_dashed(r, (s * 0.16).clamp(0.8, 1.4), (s * 0.9).max(4.0), (s * 0.6).max(3.0), LINE_BRIGHT);
        }
    }
}

/// A body the player left in the zone, and the minutes it lies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Remains {
    pub x: f64,
    pub y: f64,
    pub minutes: Option<i64>,
}

/// `paintWildRemains`: a breathing ring with a cross. Answers each label's words and where they stand (centred
/// under the ring, paper pixels) for the caller's text.
pub fn paint_wild_remains(
    c: &mut Canvas,
    view: &SheetView,
    marks: &[Remains],
    pulse: f64,
) -> Vec<(String, (f64, f64))> {
    let mut labels = Vec::new();
    for m in marks {
        let (x, y) = view.to_paper(m.x, m.y);
        let r = 7.0 + 2.5 * (0.5 + 0.5 * (pulse * std::f64::consts::TAU).sin());
        c.stroke_circle((x, y), r, 3.0, LINE_HALO);
        c.stroke_circle((x, y), r, 1.6, LINE_BRIGHT);
        c.stroke(&[(x - 3.0, y - 3.0), (x + 3.0, y + 3.0)], 2.0, LINE_RED);
        c.stroke(&[(x + 3.0, y - 3.0), (x - 3.0, y + 3.0)], 2.0, LINE_RED);
        let text = match m.minutes {
            Some(n) => format!("{REMAINS_LABEL} ({n} min)"),
            None => REMAINS_LABEL.into(),
        };
        labels.push((text, (x, y + r + 3.0)));
    }
    labels
}

/// `paintWildKeyChip`: the legend's swatch, `size` pixels a side.
pub fn paint_wild_key_chip(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f64;
    let mid = [
        (FOG_BLOOD[0] * 0.75 + FOG_ASH[0] * 0.55) / 2.0 / 255.0,
        (FOG_BLOOD[1] * 0.75 + FOG_ASH[1] * 0.55) / 2.0 / 255.0,
        (FOG_BLOOD[2] * 0.75 + FOG_ASH[2] * 0.55) / 2.0 / 255.0,
    ];
    c.fill_rect(1.5, 1.5, s - 3.0, s - 3.0, [mid[0], mid[1], mid[2], 0.7]);
    let sq = [(1.5, 1.5), (s - 1.5, 1.5), (s - 1.5, s - 1.5), (1.5, s - 1.5)];
    c.stroke_ring(&sq, 3.0, LINE_HALO);
    c.stroke_ring(&sq, 1.5, LINE_RED);
    c
}

/// A hall in the zone, its map pixel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hall {
    pub x: f64,
    pub y: f64,
}

/// `paintWildCrows`: three crows circling each hall, `t` seconds.
pub fn paint_wild_crows(c: &mut Canvas, view: &SheetView, halls: &[Hall], t: f64) {
    let px = (view.scale * 0.32).round().clamp(1.0, 3.0);
    let rr = 13.0 * px * 0.9 + 6.0;
    let ink = hex(0x0c0c10, 1.0);
    for h in halls {
        let (cx, cy) = view.to_paper(h.x + 0.5, h.y + 0.5);
        for i in 0..3 {
            let a = t * 1.3 + i as f64 * 2.1;
            let (bx, by) = ((cx + a.cos() * rr).round(), (cy + a.sin() * rr * 0.6 - 4.0).round());
            let flap = ((t * 6.0 + i as f64).floor() as i64) % 2 == 0;
            let wing = if flap { -px } else { px };
            c.fill_rect(bx, by, 2.0 * px, px, ink);
            c.fill_rect(bx - 2.0 * px, by + wing, 2.0 * px, px, ink);
            c.fill_rect(bx + 2.0 * px, by + wing, 2.0 * px, px, ink);
        }
    }
}

const SKULL: [&str; 10] = [
    "...OOOOO...",
    ".OOWWWBBOO.",
    "OWWWBBBBBSO",
    "OWWBBBBBBSO",
    "OBEEEBEEESO",
    "OBEREBERESO",
    ".OBBBEBBSO.",
    "..OSBBBSO..",
    "..OBOBOBO..",
    "...OOOOO...",
];

fn skull_ink(k: u8, dead: bool) -> u32 {
    match (k, dead) {
        (b'O', false) => 0x1b120b,
        (b'W', false) => 0xfbf4e2,
        (b'B', false) => 0xe3d6b6,
        (b'S', false) => 0xa8946c,
        (b'E', false) => 0x120c08,
        (b'O', true) => 0x2a2420,
        (b'W', true) => 0xcfc8b8,
        (b'B', true) => 0xaaa293,
        (b'S', true) => 0x7c7466,
        _ => 0x1a1612,
    }
}

/// A Greater Giant on the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Giant {
    pub x: f64,
    pub y: f64,
    pub dead: bool,
    /// The player is in its reach: its eyes glow.
    pub here: bool,
    /// Its phase, for the glow.
    pub g: f64,
}

/// `paintWildGiants`: each giant a pixel skull with a drop shadow, its eyes red (glowing when near), crossed out
/// when fallen.
pub fn paint_wild_giants(c: &mut Canvas, view: &SheetView, giants: &[Giant], t: f64) {
    let px = if view.scale >= 4.0 { 2.0 } else { 1.0 };
    let (cols, rows) = (SKULL[0].len() as f64, SKULL.len() as f64);
    let (w, h) = (cols * px, rows * px);
    for gi in giants {
        let (cx, cy) = view.to_paper(gi.x, gi.y);
        let (x0, y0) = ((cx - w / 2.0).round(), (cy - h / 2.0).round());
        let shadow = [20.0 / 255.0, 12.0 / 255.0, 6.0 / 255.0, 0.28];
        for (r, row) in SKULL.iter().enumerate() {
            for (k, ch) in row.bytes().enumerate() {
                if ch != b'.' {
                    c.fill_rect(x0 + (k as f64 + 1.0) * px, y0 + (r as f64 + 1.0) * px, px, px, shadow);
                }
            }
        }
        let glow = if gi.here { 0.75 + 0.25 * (t * 5.0 + gi.g).sin() } else { 0.0 };
        for (r, row) in SKULL.iter().enumerate() {
            for (k, ch) in row.bytes().enumerate() {
                if ch == b'.' {
                    continue;
                }
                let col = if ch == b'R' {
                    if gi.dead {
                        hex(0x1a1612, 1.0)
                    } else if gi.here {
                        [1.0, (90.0 + 90.0 * glow).round() / 255.0, 40.0 / 255.0, 1.0]
                    } else {
                        hex(0xb0281a, 1.0)
                    }
                } else {
                    hex(skull_ink(ch, gi.dead), 1.0)
                };
                c.fill_rect(x0 + k as f64 * px, y0 + r as f64 * px, px, px, col);
            }
        }
        if gi.dead {
            let n = cols.max(rows) as usize;
            let (ox, oy) = (x0 - ((n as f64 - cols) * px / 2.0).round(), y0 - ((n as f64 - rows) * px / 2.0).round());
            for pass in 0..2 {
                for k in 0..n {
                    for cc in [k, n - 1 - k] {
                        let (x, y) = (ox + cc as f64 * px, oy + k as f64 * px);
                        if pass == 0 {
                            c.fill_rect(
                                x - 1.0,
                                y - 1.0,
                                px + 2.0,
                                px + 2.0,
                                [27.0 / 255.0, 8.0 / 255.0, 5.0 / 255.0, 0.9],
                            );
                        } else {
                            c.fill_rect(x, y, px, px, hex(0xc8301f, 1.0));
                        }
                    }
                }
            }
        }
    }
}

/// `paintWildLocks`: a padlock beside each locked hall.
pub fn paint_wild_locks(c: &mut Canvas, view: &SheetView, halls: &[Hall]) {
    for h in halls {
        let (cx, cy) = view.to_paper(h.x + 0.5, h.y + 0.5);
        let (x, y) = ((cx + 6.0).round(), (cy - 7.0).round());
        c.fill_rect(x - 1.0, y - 4.0, 8.0, 10.0, [238.0 / 255.0, 222.0 / 255.0, 190.0 / 255.0, 0.92]);
        let shackle: Vec<(f64, f64)> = std::iter::once((x + 1.2, y + 0.5))
            .chain((0..=8).map(|i| {
                let a = std::f64::consts::PI * (1.0 + i as f64 / 8.0);
                (x + 3.0 + 1.8 * a.cos(), y - 1.0 + 1.8 * a.sin())
            }))
            .chain(std::iter::once((x + 4.8, y + 0.5)))
            .collect();
        c.stroke(&shackle, 1.2, hex(0x2a1a10, 1.0));
        c.fill_rect(x, y, 6.0, 5.0, hex(0x7a1f14, 1.0));
        c.fill_rect(x, y + 4.0, 6.0, 1.0, hex(0x2a1a10, 1.0));
        c.fill_rect(x + 2.5, y + 1.3, 1.0, 2.0, hex(0xf1dfb8, 1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fog_feathers_in_from_the_edge() {
        let m = super::super::zone::tests::mask();
        let (data, w, h, corner) = fog_pixels(&m, 6).unwrap();
        assert_eq!((w, h, corner), (36, 36, (-1599.0, -399.0)));
        let a = |x: usize, y: usize| data[(y * w + x) * 4 + 3];
        assert!(a(18, 18) > a(1, 18), "the heart is thicker than the edge");
        assert!(a(18, 18) <= 199);
    }

    #[test]
    fn the_zone_paints_a_red_line_and_a_skull() {
        let m = super::super::zone::tests::mask();
        let edge =
            vec![vec![(-1599.0, -399.0), (-1593.0, -399.0), (-1593.0, -393.0), (-1599.0, -393.0), (-1599.0, -399.0)]];
        let ink = WildInk::new(&m, edge).unwrap();
        let view = SheetView { ox: -1601.0, oy: -401.0, scale: 10.0 };
        let mut c = Canvas::new(100, 100);
        c.clear([1.0; 4]);
        paint_wild_zone(&mut c, &view, &ink, false, 1.0);
        paint_wild_giants(&mut c, &view, &[Giant { x: -1596.0, y: -396.0, dead: true, here: false, g: 0.0 }], 0.0);
        let red = c.get(20, 50);
        assert!(red[0] > red[1] * 1.5, "the line is red: {red:?}");
        let fogged = c.get(35, 35);
        assert!(fogged[0] < 0.9, "the fog darkens the zone: {fogged:?}");
    }
}
