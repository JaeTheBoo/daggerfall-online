//! The staff's flat region map (src/ui/staffFlatMap.js): a sheet over the game with the region's land (own region, other
//! land, sea), each player with a position as a dot coloured by their flag level and named, the staff member's ring,
//! and a list of the most urgent players. Drawn in window pixels; a press answers a [`FlatRequest`].

use dfo_ui::hud::Art;
use dfo_ui::native::{draw_img_crop, draw_rect, Metrics};
use dfo_ui::page::fit;
use dfo_ui::text::{measure_text, shadow_text, Font, Label};
use dfo_ui::Quads;

use crate::card::hex_color;

/// `STAFF_TAG_COLORS`' name cyan and plain parchment.
pub const NAME: [f64; 4] = [0x7f as f64 / 255.0, 0xe3 as f64 / 255.0, 0xf0 as f64 / 255.0, 1.0];
pub const PLAIN: [f64; 4] = [0xd8 as f64 / 255.0, 0xcf as f64 / 255.0, 0xae as f64 / 255.0, 1.0];
pub const SHEET_BG: [f64; 4] = [10.0 / 255.0, 12.0 / 255.0, 15.0 / 255.0, 0.95];
pub const RULE: [f64; 4] = [127.0 / 255.0, 227.0 / 255.0, 240.0 / 255.0, 0.25];
pub const BORDER: [f64; 4] = [127.0 / 255.0, 227.0 / 255.0, 240.0 / 255.0, 0.45];
pub const BUTTON_BG: [f64; 4] = [127.0 / 255.0, 227.0 / 255.0, 240.0 / 255.0, 0.12];
pub const SEA: [u8; 3] = [14, 22, 34];
pub const OWN: [u8; 3] = [74, 92, 70];
pub const OTHER: [u8; 3] = [36, 40, 38];
/// `FLAT_PICK_PX`: how near a press must land to a dot.
pub const FLAT_PICK_PX: f64 = 10.0;
/// The list's 240 px and its 8 px padding each side.
pub const LIST_W: f64 = 256.0;
pub const HEAD_H: f64 = 32.0;
/// The text's scale in window pixels (the JS's 13 px pixel font).
pub const TEXT_SCALE: f64 = 2.0;
pub const URGENT: &str = "Most urgent";
pub const NOBODY: &str = "Nobody with a position here right now.";
pub const NO_FLAG: &str = "no flag";

/// `FLAT_DOT`: a flag level's dot.
pub fn dot_color(level: Option<&str>) -> [f64; 4] {
    let hex = match level {
        Some("high") => "#e0503c",
        Some("medium") => "#e0a43c",
        Some("low") => "#9a9a9a",
        _ => "#c8c8c8",
    };
    hex_color(hex, [1.0; 4])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Land {
    Own,
    Other,
    Sea,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlatPlayer {
    pub id: String,
    pub name: String,
    /// The flag's words; none shows "no flag".
    pub line: Option<String>,
    /// "high", "medium", "low" or none.
    pub level: Option<String>,
    /// World pixel.
    pub px: f64,
    pub py: f64,
}

/// What the sheet shows: the region, its world-pixel box (inclusive), its players and the staff member.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlatView {
    pub name: String,
    pub hint: String,
    pub bbox: Option<[i32; 4]>,
    pub players: Vec<FlatPlayer>,
    pub me: Option<(f64, f64)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FlatRequest {
    Pick(String),
    Region(i32),
    Close,
}

/// The land picture for `bbox` (`landAt` answers each world pixel), RGBA, one texel a world pixel.
pub fn land_image(bbox: [i32; 4], land_at: &dyn Fn(i32, i32) -> Land) -> (u32, u32, Vec<u8>) {
    let (w, h) = ((bbox[2] - bbox[0] + 1) as u32, (bbox[3] - bbox[1] + 1) as u32);
    let mut px = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let c = match land_at(bbox[0] + x, bbox[1] + y) {
                Land::Own => OWN,
                Land::Sea => SEA,
                Land::Other => OTHER,
            };
            px.extend_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    (w, h, px)
}

/// The sheet's parts in window pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatLayout {
    pub sheet: [f64; 4],
    pub prev: [f64; 4],
    pub next: [f64; 4],
    pub close: [f64; 4],
    pub map: [f64; 4],
    pub list: [f64; 4],
    /// Each dot (id, x, y) on the map.
    pub dots: Vec<(String, f64, f64)>,
    /// Each list row (id, box).
    pub rows: Vec<(String, [f64; 4])>,
    /// Map scale and origin: `x = ox + (px - x0) * k`.
    pub k: f64,
    pub ox: f64,
    pub oy: f64,
}

fn inside([x, y, w, h]: [f64; 4], px: f64, py: f64) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

/// Two 14 px lines, 3 px padding above and below and the 1 px rule, as the JS row measures.
const ROW_H: f64 = 35.0;

/// The sheet inset 4% of the window; the head's buttons; the map; the list on the right.
pub fn flat_layout(v: &FlatView, width: f64, height: f64, font: &Font) -> FlatLayout {
    let sheet = [width * 0.04, height * 0.04, width * 0.92, height * 0.92];
    let bw = |t: &str| measure_text(&font.fnt, t) * TEXT_SCALE + 16.0;
    let by = sheet[1] + 5.0;
    let bh = HEAD_H - 10.0;
    let right = sheet[0] + sheet[2] - 10.0;
    let close = [right - bw("Close"), by, bw("Close"), bh];
    let next = [close[0] - 8.0 - bw(">"), by, bw(">"), bh];
    let prev = [sheet[0] + 10.0, by, bw("<"), bh];
    let body_y = sheet[1] + HEAD_H;
    let body_h = sheet[3] - HEAD_H;
    let list = [sheet[0] + sheet[2] - LIST_W, body_y, LIST_W, body_h];
    let map = [sheet[0], body_y, sheet[2] - LIST_W, body_h];
    let (mut k, mut ox, mut oy, mut dots) = (1.0, map[0], map[1], Vec::new());
    if let Some(b) = v.bbox {
        let (lw, lh) = ((b[2] - b[0] + 1) as f64, (b[3] - b[1] + 1) as f64);
        k = (map[2] / lw).min(map[3] / lh);
        ox = map[0] + (map[2] - lw * k) / 2.0;
        oy = map[1] + (map[3] - lh * k) / 2.0;
        dots = v
            .players
            .iter()
            .map(|p| (p.id.clone(), ox + (p.px - b[0] as f64) * k, oy + (p.py - b[1] as f64) * k))
            .collect();
    }
    let rows = v
        .players
        .iter()
        .enumerate()
        .map(|(i, p)| (p.id.clone(), [list[0] + 8.0, list[1] + 6.0 + 22.0 + i as f64 * ROW_H, LIST_W - 16.0, ROW_H]))
        .collect();
    FlatLayout { sheet, prev, next, close, map, list, dots, rows, k, ox, oy }
}

/// A press in window pixels.
pub fn flat_hit(l: &FlatLayout, x: f64, y: f64) -> Option<FlatRequest> {
    if inside(l.prev, x, y) {
        return Some(FlatRequest::Region(-1));
    }
    if inside(l.next, x, y) {
        return Some(FlatRequest::Region(1));
    }
    if inside(l.close, x, y) {
        return Some(FlatRequest::Close);
    }
    if let Some((id, _)) = l.rows.iter().find(|(_, r)| inside(*r, x, y)) {
        return Some(FlatRequest::Pick(id.clone()));
    }
    if inside(l.map, x, y) {
        let mut best: Option<&String> = None;
        let mut bd = FLAT_PICK_PX;
        for (id, dx, dy) in &l.dots {
            let d = (dx - x).hypot(dy - y);
            if d <= bd {
                bd = d;
                best = Some(id);
            }
        }
        return best.map(|id| FlatRequest::Pick(id.clone()));
    }
    None
}

/// Draws the sheet; `land` is [`land_image`] uploaded.
pub fn draw_flat_map(out: &mut Quads, font: &Font, v: &FlatView, l: &FlatLayout, land: Option<Art>) {
    let m = Metrics { s: 1.0, ox: 0.0, oy: 0.0 };
    let [sx, sy, sw, sh] = l.sheet;
    let text = |out: &mut Quads, t: &str, x: f64, y: f64, c: [f64; 4]| {
        let lab = Label { color: c, scale: TEXT_SCALE, shadow_offset: 1.0, ..Label::default() };
        shadow_text(out, font, t, m, x, y, lab)
    };
    draw_rect(out, m, sx - 1.0, sy - 1.0, sw + 2.0, sh + 2.0, BORDER);
    draw_rect(out, m, sx, sy, sw, sh, SHEET_BG);
    draw_rect(out, m, sx, sy + HEAD_H - 1.0, sw, 1.0, RULE);
    for (r, t) in [(l.prev, "<"), (l.next, ">"), (l.close, "Close")] {
        draw_rect(out, m, r[0], r[1], r[2], r[3], BORDER);
        draw_rect(out, m, r[0] + 1.0, r[1] + 1.0, r[2] - 2.0, r[3] - 2.0, BUTTON_BG);
        text(out, t, r[0] + 8.0, r[1] + 3.0, PLAIN);
    }
    let tx = l.prev[0] + l.prev[2] + 8.0;
    let title = format!("Region map - {}", v.name);
    let tw = text(out, &title, tx, sy + 8.0, NAME);
    let hint_room = l.next[0] - 8.0 - (tx + tw + 8.0);
    if hint_room > 0.0 && !v.hint.is_empty() {
        let hint = fit(font, &v.hint, hint_room / TEXT_SCALE);
        let hw = measure_text(&font.fnt, &hint) * TEXT_SCALE;
        text(out, &hint, l.next[0] - 8.0 - hw, sy + 8.0, PLAIN);
    }
    let [mx, my, mw, mh] = l.map;
    draw_rect(out, m, mx, my, mw, mh, [SEA[0] as f64 / 255.0, SEA[1] as f64 / 255.0, SEA[2] as f64 / 255.0, 1.0]);
    if let (Some(b), Some(a)) = (v.bbox, land) {
        let (lw, lh) = ((b[2] - b[0] + 1) as f64, (b[3] - b[1] + 1) as f64);
        draw_img_crop(out, a, m, [0.0, 0.0, a.w, a.h], [l.ox, l.oy, lw * l.k, lh * l.k]);
    }
    for (p, (_, x, y)) in v.players.iter().zip(&l.dots) {
        let c = dot_color(p.level.as_deref());
        disc(out, *x, *y, 4.0, 0.0, c);
        let label = match &p.line {
            Some(line) => format!("{} - {line}", p.name),
            None => p.name.clone(),
        };
        text(out, &label, x + 7.0, y - 14.0, c);
    }
    if let (Some(b), Some((px, py))) = (v.bbox, v.me) {
        let (x, y) = (l.ox + (px - b[0] as f64) * l.k, l.oy + (py - b[1] as f64) * l.k);
        // the canvas strokes a 2 px line on radius 6: the ring 5 to 7
        disc(out, x, y, 7.0, 5.0, NAME);
    }
    let [lx, ly, _, lh] = l.list;
    draw_rect(out, m, lx, ly, 1.0, lh, RULE);
    text(out, URGENT, lx + 8.0, ly + 6.0, NAME);
    for (p, (_, r)) in v.players.iter().zip(&l.rows) {
        text(out, &fit(font, &p.name, r[2] / TEXT_SCALE), r[0], r[1], NAME);
        let words = p.line.as_deref().unwrap_or(NO_FLAG);
        text(out, &fit(font, words, r[2] / TEXT_SCALE), r[0], r[1] + 14.0, dot_color(p.level.as_deref()));
        draw_rect(out, m, r[0], r[1] + r[3] - 2.0, r[2], 1.0, [RULE[0], RULE[1], RULE[2], 0.1]);
    }
    if v.players.is_empty() {
        text(out, &fit(font, NOBODY, (LIST_W - 16.0) / TEXT_SCALE), lx + 8.0, ly + 28.0, PLAIN);
    }
}

/// A filled circle (or a ring, `inner` > 0) of window-pixel radius `outer` at (cx, cy), as one rect a pixel row: a
/// row spans the pixels whose centres fall inside. The JS canvas antialiases the edge; this draws it hard.
fn disc(out: &mut Quads, cx: f64, cy: f64, outer: f64, inner: f64, c: [f64; 4]) {
    let m = Metrics { s: 1.0, ox: 0.0, oy: 0.0 };
    let half = |r: f64, dy: f64| if dy.abs() < r { (r * r - dy * dy).sqrt() } else { -1.0 };
    for row in (cy - outer).floor() as i32..(cy + outer).ceil() as i32 {
        let dy = row as f64 + 0.5 - cy;
        let (o, i) = (half(outer, dy), half(inner, dy));
        if o < 0.0 {
            continue;
        }
        // pixel columns whose centres lie in [a, b)
        let span = |a: f64, b: f64| ((a - 0.5).ceil(), (b - 0.5).ceil());
        let mut put = |a: f64, b: f64| {
            let (x0, x1) = span(a, b);
            if x1 > x0 {
                draw_rect(out, m, x0, row as f64, x1 - x0, 1.0, c);
            }
        };
        if i < 0.0 {
            put(cx - o, cx + o);
        } else {
            put(cx - o, cx - i);
            put(cx + i, cx + o);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn land_and_dots() {
        let (w, h, px) = land_image([10, 20, 11, 20], &|x, _| if x == 10 { Land::Own } else { Land::Sea });
        assert_eq!((w, h), (2, 1));
        assert_eq!(&px[..4], &[74, 92, 70, 255]);
        assert_eq!(&px[4..8], &[14, 22, 34, 255]);
        assert_eq!(dot_color(Some("high")), hex_color("#e0503c", [0.0; 4]));
        // a radius-4 disc centred on a pixel corner spans 8 pixel rows, one rect each
        let mut q = Quads::new();
        disc(&mut q, 10.0, 10.0, 4.0, 0.0, [1.0; 4]);
        assert_eq!(q.len(), 8);
    }
}
