//! The plaque under the crosshair (Enhanced skin), ported from `src/ui/worldPlaque.js` and its dress in
//! `src/ui/enhanced/enhancedStyle.js` (`.wplaque`): the thing's title (a player's Renown boxed before it), its sub-lines, and for a
//! pile its rows (a window of [`HOVER_MAX`] about the lit row, "N more above", "and N more"), or for a thing with
//! verbs its acts; beside the list, the lit row's numbers.
//!
//! What the hover resolves (src/systems/worldHover.js `resolveHover`) and the quick-loot fold are the rules crate's:
//! the plaque reads a resolved [`PlaqueFrame`] and draws it. It takes no input (the CSS's `pointer-events: none`).
//! Departure: long titles and rows are cut with an ellipsis rather than wrapped.

use crate::draw::{bordered, fill, fit, hex, shadow_line, Rgba};
use crate::loot_tier::{draw_gem, draw_wash};
use dfo_ui::Quads;
use dfo_ui_enhanced::webfont::WebFace;

/// The plaque's widest (CSS px), the stats panel's width, its gap and the margin it keeps from the window's edge.
pub const PLAQUE_MAX_W: f64 = 300.0;
pub const PLAQUE_MIN_W: f64 = 190.0;
pub const STATS_W: f64 = 190.0;
pub const STATS_GAP: f64 = 8.0;
pub const STATS_MARGIN: f64 = 12.0;
/// From the crosshair's arm to the plaque's top.
pub const PLAQUE_GAP: f64 = 18.0;
/// src/systems/worldHover.js `HOVER_MAX`: rows a pile shows at once.
pub const HOVER_MAX: usize = 6;
/// src/systems/roomLoot.js `PLAQUE_MINE_TAG`.
pub const PLAQUE_MINE_TAG: &str = "yours";
const PAD_X: f64 = 14.0;
const PAD_Y: f64 = 10.0;
const BORDER: f64 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlaqueKind {
    /// A name and sub-lines only.
    #[default]
    Plain,
    Items,
    Actions,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlaqueRow {
    pub name: String,
    pub stack: Option<u32>,
    pub rarity: Option<String>,
    pub mine: bool,
    /// A refused verb: its reason is in its name.
    pub disabled: bool,
}

/// A resolved hover frame, as src/systems/worldHover.js hands it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlaqueFrame {
    pub key: String,
    pub kind: PlaqueKind,
    /// May hold several lines (`\n`).
    pub title: String,
    pub renown: Option<String>,
    pub subs: Vec<String>,
    pub rows: Vec<PlaqueRow>,
    pub empty: bool,
    pub above: usize,
    pub rest: usize,
    /// Somebody else's container: the title in ember.
    pub private: bool,
}

/// One of the lit row's numbers: a label and its value, or a note (no label).
#[derive(Debug, Clone, PartialEq)]
pub struct StatRow {
    pub label: Option<String>,
    pub text: String,
}

/// Where the stats panel stands (`statsSide`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatsSide {
    Right,
    Left,
    Below,
}

/// `statsSide`: right of the plaque when it fits, else left, else under the list.
pub fn stats_side(anchor_x: f64, viewport_w: f64) -> StatsSide {
    let need = PLAQUE_MAX_W / 2.0 + STATS_GAP + STATS_W + STATS_MARGIN;
    if !anchor_x.is_finite() || !viewport_w.is_finite() || viewport_w <= 0.0 {
        return StatsSide::Below;
    }
    if anchor_x + need <= viewport_w {
        StatsSide::Right
    } else if anchor_x - need >= 0.0 {
        StatsSide::Left
    } else {
        StatsSide::Below
    }
}

/// `plaqueAnchor`: the plaque's centre x and top under the crosshair (`largeHudHeight` the classic HUD's bar, `scale`
/// the HUD's scale), CSS pixels.
pub fn plaque_anchor(width: f64, height: f64, large_hud_height: f64, scale: f64, dpr: f64) -> Option<(f64, f64)> {
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let cy = (height - large_hud_height) / 2.0;
    Some((width / 2.0 / dpr, (cy + dfo_ui::hud::CROSSHAIR_ARM * scale) / dpr + PLAQUE_GAP))
}

/// `plaqueWindow`: an item frame of more than `max` rows cut to the window about `lit` (kept from `from` when it
/// can be), with its rows above and below counted. Returns the frame and its top row.
pub fn plaque_window(f: &PlaqueFrame, lit: Option<usize>, from: usize, max: usize) -> (PlaqueFrame, usize) {
    let n = f.rows.len();
    if f.kind != PlaqueKind::Items || n <= max {
        return (f.clone(), 0);
    }
    let mut top = from.min(n - max);
    if let Some(l) = lit.filter(|&l| l < n) {
        if l < top {
            top = l;
        } else if l >= top + max {
            top = l + 1 - max;
        }
    }
    let rows = f.rows[top..top + max].to_vec();
    (PlaqueFrame { rows, above: top, rest: n - top - max + f.rest, ..f.clone() }, top)
}

/// `bodyStackText`: the sub-line a pile of bodies adds.
pub fn body_stack_text(count: u32) -> String {
    format!("{count} bodies")
}

/// The faces the plaque sets in: the title (15px), a row (14px), and the small lines (12px).
pub struct PlaqueFaces<'a> {
    pub title: &'a WebFace,
    pub row: &'a WebFace,
    pub small: &'a WebFace,
}

const SHADOW: Rgba = [0.0, 0.0, 0.0, 0.85];

fn colours() -> (Rgba, Rgba, Rgba, Rgba) {
    (hex("#d8cfae", 1.0), hex("#9c937d", 1.0), hex("#c08a3e", 1.0), hex("#7d7460", 1.0))
}

/// Where the plaque stands: its centre x and top (from [`plaque_anchor`]) and the window's width, CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaqueAt {
    pub x: f64,
    pub top: f64,
    pub viewport_w: f64,
}

/// Draws `f` (already windowed) centred on `at.x` with its top at `at.top`; `sel` the lit row in the window and
/// `stats` its numbers. Returns the plaque's rect.
pub fn draw_plaque(
    out: &mut Quads,
    faces: &PlaqueFaces,
    f: &PlaqueFrame,
    sel: Option<usize>,
    stats: &[StatRow],
    at: PlaqueAt,
) -> [f64; 4] {
    let PlaqueAt { x: anchor_x, top, viewport_w } = at;
    let (text, dim, brass, edge) = colours();
    let bone = hex("#e9e4d9", 1.0);
    let actions = f.kind == PlaqueKind::Actions;
    let list = matches!(f.kind, PlaqueKind::Items | PlaqueKind::Actions);
    let side = stats_side(anchor_x, viewport_w);
    // the content's natural width, clamped by the min and max widths
    let mut want: f64 = 0.0;
    for (i, l) in f.title.split('\n').enumerate() {
        let renown = if i == 0 { f.renown.as_ref().map_or(0.0, |r| faces.small.width(r) + 10.0) } else { 0.0 };
        want = want.max(faces.title.width(l) + renown);
    }
    for s in &f.subs {
        want = want.max(faces.small.width(s));
    }
    for r in &f.rows {
        let tail = r.stack.map_or(0.0, |n| faces.small.width(&format!("\u{d7}{n}")) + 10.0)
            + if r.mine { faces.small.width(PLAQUE_MINE_TAG) + 6.0 } else { 0.0 };
        let gem = if r.rarity.as_deref().and_then(crate::loot_tier::tier_colour).is_some() { 16.0 } else { 0.0 };
        want = want.max(faces.row.width(&r.name) + tail + gem);
    }
    let inner_max = PLAQUE_MAX_W - 2.0 * (PAD_X + BORDER);
    let inner = want.min(inner_max).max(PLAQUE_MIN_W - 2.0 * (PAD_X + BORDER));
    let w = inner + 2.0 * (PAD_X + BORDER);
    let x = anchor_x - w / 2.0;
    let ix = x + BORDER + PAD_X;
    // heights: line-height 1.4 for the title and subs, 1.5 for a row
    let (title_lh, sub_lh, row_lh) = (15.0 * 1.4, 12.0 * 1.4, 14.0 * 1.5);
    let title_lines: Vec<&str> = f.title.split('\n').collect();
    let mut h = BORDER + PAD_Y + title_lines.len() as f64 * title_lh + f.subs.len() as f64 * sub_lh;
    if list {
        h += 8.0 + 2.0 + 8.0;
        let extra_rows = usize::from(f.empty) + usize::from(f.above > 0) + usize::from(f.rest > 0);
        h += f.rows.len() as f64 * row_lh + extra_rows as f64 * 12.0 * 1.5;
    }
    let below = !stats.is_empty() && f.kind == PlaqueKind::Items && side == StatsSide::Below;
    if below {
        h += 8.0 + 1.0 + 6.0 + stats.len() as f64 * 18.0;
    }
    h += PAD_Y + BORDER;
    bordered(out, [x, top, w, h], [10.0 / 255.0, 12.0 / 255.0, 17.0 / 255.0, 0.9], edge, BORDER);
    let title_col = if f.private {
        hex("#e0875a", 1.0)
    } else if actions {
        bone
    } else {
        text
    };
    let sub_col = if f.private { hex("#a8674a", 1.0) } else { dim };
    let mut y = top + BORDER + PAD_Y;
    for (i, l) in title_lines.iter().enumerate() {
        let renown = if i == 0 { f.renown.as_deref() } else { None };
        let rw = renown.map_or(0.0, |r| faces.small.width(r) + 10.0);
        let l = fit(faces.title, l, inner - rw);
        let lw = faces.title.width(&l) + rw;
        let mut lx = ix + (inner - lw) / 2.0;
        let ly = y + (title_lh - faces.title.line_h) / 2.0;
        if let Some(r) = renown {
            let bw = faces.small.width(r) + 4.0;
            bordered(
                out,
                [lx, ly + 2.0, bw, faces.small.line_h + 2.0],
                [14.0 / 255.0, 16.0 / 255.0, 19.0 / 255.0, 0.6],
                hex("#f2c46b", 0.8),
                1.0,
            );
            faces.small.draw(out, r, lx + 2.0, ly + 3.0, hex("#f2c46b", 1.0));
            lx += rw;
        }
        shadow_line(out, faces.title, &l, lx, ly, title_col, SHADOW);
        y += title_lh;
    }
    for s in &f.subs {
        let s = fit(faces.small, s, inner);
        let sx = ix + (inner - faces.small.width(&s)) / 2.0;
        shadow_line(out, faces.small, &s, sx, y + (sub_lh - faces.small.line_h) / 2.0, sub_col, SHADOW);
        y += sub_lh;
    }
    if !list {
        return [x, top, w, h];
    }
    y += 8.0;
    fill(out, x + BORDER, y, w - 2.0 * BORDER, 2.0, [125.0 / 255.0, 116.0 / 255.0, 96.0 / 255.0, 0.3]);
    y += 2.0 + 8.0;
    let small_row = |out: &mut Quads, y: &mut f64, t: &str| {
        shadow_line(out, faces.small, t, ix, *y + (18.0 - faces.small.line_h) / 2.0, dim, SHADOW);
        *y += 18.0;
    };
    if f.empty {
        small_row(out, &mut y, "Empty");
    }
    if f.above > 0 {
        small_row(out, &mut y, &format!("{} more above", f.above));
    }
    let sel_ground = [125.0 / 255.0, 116.0 / 255.0, 96.0 / 255.0, 0.28];
    let edge_gem = hex("#0b0805", 1.0);
    for (i, r) in f.rows.iter().enumerate() {
        let lit = sel == Some(i);
        let band = [x + BORDER, y, w - 2.0 * BORDER, row_lh];
        let tier = r.rarity.as_deref().filter(|t| crate::loot_tier::tier_colour(t).is_some());
        match tier {
            Some(t) if !actions => draw_wash(out, band, t, 0.2, lit, Some(sel_ground)),
            _ if lit => fill(out, band[0], band[1], band[2], band[3], sel_ground),
            _ => {}
        }
        if lit {
            fill(out, band[0], band[1], 2.0, band[3], brass);
        }
        let ty = y + (row_lh - faces.row.line_h) / 2.0;
        let mut nx = ix;
        if let (Some(t), false) = (tier, actions) {
            nx += draw_gem(out, nx, y + (row_lh - 9.0) / 2.0, t, edge_gem);
        }
        // the count and the mine tag sit at the right edge
        let mut tail_x = ix + inner;
        if r.mine {
            let tw = faces.small.width(PLAQUE_MINE_TAG);
            tail_x -= tw;
            shadow_line(
                out,
                faces.small,
                PLAQUE_MINE_TAG,
                tail_x,
                y + (row_lh - faces.small.line_h) / 2.0,
                [brass[0], brass[1], brass[2], 0.85],
                SHADOW,
            );
            tail_x -= 6.0;
        }
        if let Some(n) = r.stack {
            let c = format!("\u{d7}{n}");
            let cw = faces.small.width(&c);
            tail_x -= cw;
            shadow_line(out, faces.small, &c, tail_x, y + (row_lh - faces.small.line_h) / 2.0, brass, SHADOW);
            tail_x -= 10.0;
        }
        let name_col = if actions {
            if r.disabled {
                hex("#c8c2b4", 1.0)
            } else {
                bone
            }
        } else {
            tier.and_then(crate::loot_tier::tier_colour).unwrap_or(text)
        };
        let name = fit(faces.row, &r.name, tail_x - nx);
        shadow_line(out, faces.row, &name, nx, ty, name_col, SHADOW);
        y += row_lh;
    }
    if f.rest > 0 {
        small_row(out, &mut y, &format!("and {} more", f.rest));
    }
    if stats.is_empty() || f.kind != PlaqueKind::Items {
        return [x, top, w, h];
    }
    // the lit row's numbers: a box of their own beside the plaque, or a section under the list
    let stat_row = |out: &mut Quads, sx: f64, sw: f64, y: f64, r: &StatRow| {
        let ly = y + (18.0 - faces.small.line_h) / 2.0;
        match &r.label {
            Some(l) => {
                shadow_line(out, faces.small, l, sx, ly, dim, SHADOW);
                let lw = faces.small.width(l) + 10.0;
                let v = fit(faces.small, &r.text, sw - lw);
                shadow_line(out, faces.small, &v, sx + sw - faces.small.width(&v), ly, text, SHADOW);
            }
            None => shadow_line(out, faces.small, &fit(faces.small, &r.text, sw), sx, ly, hex("#a49a80", 1.0), SHADOW),
        }
    };
    if below {
        y += 8.0;
        fill(out, ix, y, inner, 1.0, [125.0 / 255.0, 116.0 / 255.0, 96.0 / 255.0, 0.35]);
        y += 7.0;
        for r in stats {
            stat_row(out, ix, inner, y, r);
            y += 18.0;
        }
    } else {
        let sx = if side == StatsSide::Right { x + w + STATS_GAP } else { x - STATS_GAP - STATS_W };
        let sh = 2.0 * (BORDER + 8.0) + stats.len() as f64 * 18.0;
        bordered(out, [sx, top, STATS_W, sh], [10.0 / 255.0, 12.0 / 255.0, 17.0 / 255.0, 0.9], edge, BORDER);
        let (rx, rw) = (sx + BORDER + 10.0, STATS_W - 2.0 * (BORDER + 10.0));
        for (i, r) in stats.iter().enumerate() {
            stat_row(out, rx, rw, top + BORDER + 8.0 + i as f64 * 18.0, r);
        }
    }
    [x, top, w, h]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_go_right_then_left_then_below() {
        assert_eq!(stats_side(480.0, 960.0), StatsSide::Right);
        assert_eq!(stats_side(800.0, 960.0), StatsSide::Left);
        assert_eq!(stats_side(200.0, 400.0), StatsSide::Below);
        assert_eq!(stats_side(f64::NAN, 960.0), StatsSide::Below);
    }

    #[test]
    fn the_window_follows_the_lit_row() {
        let rows = (0..10).map(|i| PlaqueRow { name: format!("r{i}"), ..Default::default() }).collect();
        let f = PlaqueFrame { kind: PlaqueKind::Items, rows, rest: 2, ..Default::default() };
        let (w, top) = plaque_window(&f, Some(8), 0, HOVER_MAX);
        assert_eq!((top, w.above, w.rest, w.rows[0].name.as_str()), (3, 3, 3, "r3"));
        let (w, top) = plaque_window(&f, Some(1), 3, HOVER_MAX);
        assert_eq!((top, w.above, w.rest), (1, 1, 5));
        let (w, top) = plaque_window(&f, None, 99, HOVER_MAX);
        assert_eq!((top, w.rows.len()), (4, 6));
    }

    #[test]
    fn the_anchor_sits_under_the_crosshair() {
        assert_eq!(plaque_anchor(960.0, 600.0, 0.0, 1.0, 1.0), Some((480.0, 300.0 + 4.0 + 18.0)));
        assert_eq!(plaque_anchor(0.0, 600.0, 0.0, 1.0, 1.0), None);
        assert_eq!(body_stack_text(3), "3 bodies");
    }
}
