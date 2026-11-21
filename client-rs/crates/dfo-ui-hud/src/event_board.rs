//! The event board, ported from `src/ui/eventBoard.js`: one plate at the HUD's left edge. Its rows are the shared
//! events a player can still reach (each one's name, its clock, the way and where, a raid's count while it runs); its
//! news stands at its head (the kind and phase, the event's own row opened, and the events' lines as its notes). The
//! rows and the news come from `dfo_events::board` through the app's host; here is the plate's place, its height and its
//! drawing. Nothing on it takes the pointer.
//!
//! Departures: the news's slide-in from the edge is not drawn (it stands at rest); the board's spoken region is
//! browser-only.

use dfo_ui::text::Font;
use dfo_ui::Quads;

use crate::kit::{border, ellipsis, fill, kit_frame, rgb, text_shadow, text_w, wrap};

/// `EVENT_READ_MS`: the source is read this often at most.
pub const EVENT_READ_MS: f64 = 500.0;
/// `EVENT_LAYOUT_MS`: the plate's room is measured this often.
pub const EVENT_LAYOUT_MS: f64 = 250.0;
/// `EVENT_GAP_PX`: the air the plate keeps above and below.
pub const EVENT_GAP_PX: f64 = 8.0;
/// `EVENT_TALL_ROWS`: a tall screen's rows at most.
pub const EVENT_TALL_ROWS: usize = 4;
/// `EVENT_TALL_PX`: a screen this tall is a tall one.
pub const EVENT_TALL_PX: f64 = 900.0;
/// `EVENT_CLASSIC_FOOT`: where no enhanced HUD stands, the plate keeps over this share of the screen's foot.
pub const EVENT_CLASSIC_FOOT: f64 = 0.22;
/// The plate's left edge, px (`left: 14px`).
pub const EVENT_LEFT: f64 = 14.0;

/// `eventRowsFor(h)`: the rows the board stands at most for a screen `h` px tall (`desk` on a desk's).
pub fn event_rows_for(h: f64, desk: usize) -> usize {
    if h >= EVENT_TALL_PX {
        EVENT_TALL_ROWS
    } else {
        desk
    }
}

/// `eventBoardPlace`: the plate's top (under the lowest box above its span, never higher than its home) and its room
/// (to the highest box below). Boxes are `[left, top, right, bottom]`; `classic` where no enhanced HUD stands.
pub fn event_board_place(
    vh: f64,
    (left, right): (f64, f64),
    above: &[[f64; 4]],
    below: &[[f64; 4]],
    classic: bool,
) -> (f64, f64) {
    let crosses = |r: &&[f64; 4]| r[2] > left && r[0] < right && r[3] > r[1];
    let home = (0.4 * vh).clamp(244.0, 460.0);
    let top = above.iter().filter(crosses).map(|r| r[3] + EVENT_GAP_PX).fold(home, f64::max);
    let foot = if classic { vh * (1.0 - EVENT_CLASSIC_FOOT) } else { vh - EVENT_GAP_PX };
    let floor = below.iter().filter(crosses).filter(|r| r[3] > top).map(|r| r[1] - EVENT_GAP_PX).fold(foot, f64::min);
    (top, (floor - top).max(0.0))
}

/// `EVENT_KIND_CSS`: a kind's mark (the Timers window's own colours).
pub fn kind_color(kind: &str) -> [f64; 4] {
    let hex = match kind {
        "gate" => 0xe2554c,
        "serpent" => 0x3fd6c6,
        "super" => 0xe8b24a,
        "star" => 0xb9a2ff,
        "raid" => 0xf2c46b,
        "festival" => 0x9fd18b,
        "season" => 0xd9a441,
        _ => return rgb(0x9c937d, 1.0),
    };
    rgb(hex, 1.0)
}

/// One row as the plate shows it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RowView {
    pub kind: String,
    pub title: String,
    pub clock: String,
    pub live: bool,
    /// The way, then where (`whereOf`).
    pub where_: String,
    pub detail: String,
}

/// The news at the plate's head.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NewsView {
    pub kind: String,
    /// The heading with its phase ("Starfall · Under way").
    pub heading: String,
    /// Its event's row opened, where it has one (its `kind` and `live` read off it).
    pub row: Option<RowView>,
    pub notes: Vec<String>,
}

/// What the plate shows.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoardView {
    pub title: String,
    pub news: Vec<NewsView>,
    pub rows: Vec<RowView>,
    /// "2 more in Timers", empty for none.
    pub more: String,
}

const W: f64 = 300.0;
const GROUND: [f64; 4] = [15.0 / 255.0, 17.0 / 255.0, 22.0 / 255.0, 0.92];
const BEVEL: [u32; 4] = [0x9a9079, 0x7a7260, 0x3a352a, 0x25221b];
const GROOVE: [f64; 4] = [163.0 / 255.0, 152.0 / 255.0, 128.0 / 255.0, 0.22];
const INK: [f64; 4] = rgb(0xe9e4d9, 1.0);
const WHITE: [f64; 4] = rgb(0xffffff, 1.0);
const CLOCK: [f64; 4] = rgb(0xf3cf86, 1.0);
const CLOCK_LIVE: [f64; 4] = rgb(0x9fe8b4, 1.0);
const WHERE: [f64; 4] = rgb(0xb7ae97, 1.0);
const QUIET: [f64; 4] = rgb(0x9a9486, 1.0);
/// The plate's frame and padding: content starts this far in.
const PAD_X: f64 = 12.0;
const PAD_TOP: f64 = 9.0;
const PAD_FOOT: f64 = 10.0;

/// The plate's width in a `vw`-wide view: min(300, vw - 28); 240 on a phone's.
pub fn plate_width(vw: f64) -> f64 {
    let cap = if vw <= 640.0 { 240.0 } else { W };
    cap.min(vw - 28.0).max(0.0)
}

/// One laid-out piece of the plate, top-down.
enum Item {
    /// A line box `h` tall: its texts as (text, x offset from the content's left, size, ink); `pad` the air over the
    /// glyphs inside it.
    Line {
        h: f64,
        pad: f64,
        parts: Vec<(String, f64, f64, [f64; 4])>,
    },
    /// The 1 px groove between two rows.
    Rule,
    /// Air.
    Gap(f64),
    /// A news block's start (its kind's colour) and end.
    NewsOn([f64; 4]),
    NewsOff,
    /// A row's diamond, at the next line.
    Mark([f64; 4]),
}

/// The plate's pieces for content `cw` wide (the CSS's line boxes, measured off the JS sheet).
fn layout(font: &Font, v: &BoardView, cw: f64) -> Vec<Item> {
    let line = |h: f64, pad: f64, parts: Vec<(String, f64, f64, [f64; 4])>| Item::Line { h, pad, parts };
    let mut out = vec![line(17.0, 3.0, vec![(v.title.to_uppercase(), 0.0, 11.0, CLOCK)])];
    // the news: 11 px in, 8 px off the right
    let nw = cw - 19.0;
    for n in &v.news {
        out.push(Item::Gap(2.0));
        out.push(Item::NewsOn(kind_color(&n.kind)));
        out.push(line(19.0, 6.0, vec![(n.heading.to_uppercase(), 11.0, 11.0, kind_color(&n.kind))]));
        if let Some(r) = &n.row {
            let clock_w = if r.clock.is_empty() { 0.0 } else { text_w(font, &r.clock, 13.0) + 8.0 };
            let ink = if r.live { CLOCK_LIVE } else { CLOCK };
            for (i, l) in wrap(font, &r.title, 15.0, nw - clock_w).into_iter().enumerate() {
                let mut parts = vec![(l, 11.0, 15.0, WHITE)];
                if i == 0 && !r.clock.is_empty() {
                    parts.push((r.clock.clone(), 11.0 + nw - clock_w + 8.0, 13.0, ink));
                }
                out.push(if i == 0 { line(20.75, 3.5, parts) } else { line(18.75, 1.5, parts) });
            }
            for (s, ink) in [(&r.where_, rgb(0xc9c0a8, 1.0)), (&r.detail, QUIET)] {
                for l in wrap(font, s, 12.0, nw) {
                    out.push(line(17.6, 3.5, vec![(l, 11.0, 12.0, ink)]));
                }
            }
        }
        for s in &n.notes {
            for (i, l) in wrap(font, s, 13.0, nw).into_iter().enumerate() {
                out.push(line(
                    17.55 + if i == 0 { 4.0 } else { 0.0 },
                    if i == 0 { 6.0 } else { 2.0 },
                    vec![(l, 11.0, 13.0, INK)],
                ));
            }
        }
        out.push(Item::Gap(7.0));
        out.push(Item::NewsOff);
        out.push(Item::Gap(6.0));
    }
    for (i, r) in v.rows.iter().enumerate() {
        if i > 0 {
            out.push(Item::Rule);
        }
        let clock_w = if r.clock.is_empty() { 0.0 } else { text_w(font, &r.clock, 13.0) + 8.0 };
        let mut top = vec![(ellipsis(font, &r.title, 14.0, cw - 12.0 - clock_w), 12.0, 14.0, WHITE)];
        if !r.clock.is_empty() {
            top.push((r.clock.clone(), cw - clock_w + 8.0, 13.0, if r.live { CLOCK_LIVE } else { CLOCK }));
        }
        out.push(Item::Mark(kind_color(&r.kind)));
        out.push(line(21.5, 6.0, top));
        for (s, ink) in [(&r.where_, WHERE), (&r.detail, QUIET)] {
            if !s.is_empty() {
                out.push(line(15.6, 2.0, vec![(ellipsis(font, s, 12.0, cw - 12.0), 12.0, 12.0, ink)]));
            }
        }
        out.push(Item::Gap(4.0));
    }
    if !v.more.is_empty() {
        out.push(line(16.0, 4.0, vec![(v.more.clone(), 0.0, 11.0, QUIET)]));
    }
    out
}

fn height_of(items: &[Item]) -> f64 {
    let h = |i: &Item| match i {
        Item::Line { h, .. } => *h,
        Item::Rule => 1.0,
        Item::Gap(g) => *g,
        _ => 0.0,
    };
    PAD_TOP + items.iter().map(h).sum::<f64>() + PAD_FOOT
}

/// The plate's height in a `vw`-wide view (the host cuts rows while it stands taller than its room).
pub fn plate_height(font: &Font, v: &BoardView, vw: f64) -> f64 {
    height_of(&layout(font, v, plate_width(vw) - 2.0 * PAD_X))
}

/// A kind's diamond mark (`\25c6`), `s` px across, its top-left at `(x, y)`.
fn diamond(out: &mut Quads, x: f64, y: f64, s: usize, color: [f64; 4]) {
    let half = s / 2;
    for k in 0..s {
        let w = 2 * k.min(s - 1 - k) + 1;
        fill(out, [x + (half - w / 2) as f64, y + k as f64, w as f64, 1.0], color);
    }
}

/// `text_shadow` where the FNT faces have no middle dot (`·`, the board's joint): each one is a 2 px square at the
/// glyphs' middle.
fn dotted(out: &mut Quads, font: &Font, s: &str, x: f64, y: f64, size: f64, ink: [f64; 4]) {
    let mut x = x;
    for (i, part) in s.split('\u{b7}').enumerate() {
        if i > 0 {
            let dot = (size / 6.0).round().max(1.0);
            fill(out, [x + 1.0, y + 1.0 + (size / 2.0 - dot).round(), dot, dot], rgb(0x050608, ink[3]));
            fill(out, [x, y + (size / 2.0 - dot).round(), dot, dot], ink);
            x += dot + 2.0;
        }
        x += text_shadow(out, font, part, x, y, size, ink);
    }
}

/// Draws the plate with its top-left at `(EVENT_LEFT, top)` in a `vw`-wide view. Answers its rect.
pub fn draw(out: &mut Quads, font: &Font, v: &BoardView, vw: f64, top: f64) -> [f64; 4] {
    let (x, w) = (EVENT_LEFT, plate_width(vw));
    let cw = w - 2.0 * PAD_X;
    let items = layout(font, v, cw);
    // the kit's frame stands a pixel out on every side but the foot (measured off the JS)
    let r = [x - 1.0, top - 1.0, w + 2.0, height_of(&items)];
    let inner = kit_frame(out, r, BEVEL, GROUND, [0.0, 0.0, 0.0, 0.4]);
    border(out, inner, 1.0, rgb(0x07090b, 1.0));
    let (cx, mut y) = (x + PAD_X, top + PAD_TOP);
    let mut news: Option<(f64, [f64; 4])> = None;
    let mut mark = None;
    for it in items {
        match it {
            Item::Rule => {
                fill(out, [cx, y, cw, 1.0], GROOVE);
                y += 1.0;
            }
            Item::Gap(g) => y += g,
            Item::NewsOn(c) => news = Some((y, c)),
            Item::NewsOff => {
                if let Some((from, c)) = news.take() {
                    // the block's ground and its kind's inset edge, under the lines already drawn: the ground is
                    // see-through, so drawing it after leaves the words as bright as the JS's
                    fill(out, [cx, from, cw, y - from], [1.0, 1.0, 1.0, 0.05]);
                    fill(out, [cx, from, 3.0, y - from], c);
                }
            }
            Item::Mark(c) => mark = Some(c),
            Item::Line { h, pad, parts } => {
                if let Some(c) = mark.take() {
                    diamond(out, cx, y + pad + 3.0, 5, c);
                }
                for (s, dx, size, ink) in parts {
                    dotted(out, font, &s, cx + dx, (y + pad).round(), size, ink);
                }
                y += h;
            }
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn place_stands_under_what_is_above_and_over_what_is_below() {
        // home: 40% of 720 = 288
        assert_eq!(event_board_place(720.0, (14.0, 314.0), &[], &[], false), (288.0, 720.0 - 8.0 - 288.0));
        // the chat's box reaching 400 pushes it under; a box off its span does not
        let chat = [10.0, 100.0, 400.0, 400.0];
        let off = [500.0, 100.0, 700.0, 600.0];
        assert_eq!(event_board_place(720.0, (14.0, 314.0), &[chat, off], &[], false).0, 408.0);
        // the hotbar at 650 ends its room
        let bar = [0.0, 650.0, 900.0, 700.0];
        assert_eq!(event_board_place(720.0, (14.0, 314.0), &[], &[bar], false).1, 650.0 - 8.0 - 288.0);
        // classic: the foot's share
        let (top, room) = event_board_place(1000.0, (14.0, 314.0), &[], &[], true);
        assert_eq!(top, 400.0);
        assert!((room - (780.0 - 400.0)).abs() < 1e-9);
        // a tall screen keeps its ceiling
        assert_eq!(event_board_place(2000.0, (14.0, 314.0), &[], &[], false).0, 460.0);
    }

    #[test]
    fn rows_for_tall_and_desk_screens() {
        assert_eq!(event_rows_for(900.0, 3), 4);
        assert_eq!(event_rows_for(720.0, 3), 3);
    }

    #[test]
    fn kinds_wear_the_timers_colours() {
        assert_eq!(kind_color("gate"), rgb(0xe2554c, 1.0));
        assert_eq!(kind_color("nope"), rgb(0x9c937d, 1.0));
    }

    #[test]
    fn plate_width_follows_the_view() {
        assert_eq!(plate_width(960.0), 300.0);
        assert_eq!(plate_width(600.0), 240.0);
        assert_eq!(plate_width(200.0), 172.0);
    }
}
